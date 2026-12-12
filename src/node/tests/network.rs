//! 多節點整合測試：在本機開 3 個真的節點（隨機 port），用 HTTP API 和 websocket 互相連線。

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use blockchain_from_scratch::filechain::{
    CerLevel, ChainKey, FileHit, Upload, prepare_upload, read_hit,
};
use blockchain_from_scratch::params::ChainParams;
use blockchain_from_scratch::wallet::Wallet;
use chain_node::{AppState, peers, serve};
use serde_json::{Value, json};
use tokio::net::TcpListener;

/// 開一個節點，回傳它的 HTTP 網址（例如 `http://127.0.0.1:54321`）。所有節點共用同一把鏈金鑰。
async fn start_node(chain_key: &ChainKey) -> Result<(String, Arc<AppState>)> {
    let state = AppState::new(ChainParams::fixed_difficulty(6), chain_key.clone())?;
    // port 0：讓作業系統挑一個沒人用的 port，測試才不會跟別的程式撞到。
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    tokio::spawn(serve(listener, state.clone()));
    Ok((format!("http://{address}"), state))
}

fn ws(url: &str) -> String {
    url.replacen("http://", "ws://", 1)
}

async fn get(client: &reqwest::Client, url: &str) -> reqwest::Result<Value> {
    client
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
}

async fn post(client: &reqwest::Client, url: &str, body: Value) -> reqwest::Result<Value> {
    client
        .post(url)
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
}

/// 每 50 毫秒檢查一次，最多等 10 秒。
async fn eventually<F, Fut>(what: &str, mut check: F) -> Result<()>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<bool>>,
{
    for _ in 0..200 {
        if check().await? {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    bail!("等不到：{what}");
}

#[tokio::test]
async fn three_nodes_share_files_and_blocks() -> Result<()> {
    let chain_key = ChainKey::generate()?;
    let (n1, _) = start_node(&chain_key).await?;
    let (n2, _) = start_node(&chain_key).await?;
    let (n3, s3) = start_node(&chain_key).await?;
    let client = reqwest::Client::builder().build()?;

    // 節點 2 透過 API 連到節點 1；節點 3 用程式直接連到 1 和 2（跟啟動時的 PEERS 一樣）。
    assert_eq!(
        post(&client, &format!("{n2}/addPeer"), json!({"peer": ws(&n1)})).await?,
        json!({"status": true})
    );
    peers::connect(s3.clone(), ws(&n1)).await?;
    peers::connect(s3, ws(&n2)).await?;
    eventually("節點 1 有兩個連線", || async {
        Ok(get(&client, &format!("{n1}/peers"))
            .await?
            .as_array()
            .context("節點應回傳陣列")?
            .len()
            == 2)
    })
    .await?;

    // 從節點 1 上傳一個檔案。
    let public_key = get(&client, &format!("{n1}/getPublicKey")).await?["public_key"]
        .as_str()
        .context("缺少 public_key")?
        .to_string();
    let file = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/images/samples/sample-sunrise.png"
    ))?;
    let upload = Upload {
        file: &file,
        certificate_owner: "Miles",
        cer_level: CerLevel::Low,
        unit_name: "AMERICA",
        timestamp: 1_700_000_000_000,
    };
    let data = prepare_upload(upload, &Wallet::generate()?, &public_key)?;
    post(
        &client,
        &format!("{n1}/addData"),
        serde_json::to_value(&data)?,
    )
    .await?;

    eventually("檔案廣播到節點 3 的 pool", || async {
        Ok(get(&client, &format!("{n3}/poolList"))
            .await?
            .as_array()
            .context("節點應回傳陣列")?
            .len()
            == 1)
    })
    .await?;

    // 節點 2 出塊。
    let block = post(&client, &format!("{n2}/mineBlock"), json!({})).await?;
    assert_eq!(block["index"], 1);
    for node in [&n1, &n3] {
        eventually("區塊傳到其他節點", || async {
            Ok(get(&client, &format!("{node}/blocks"))
                .await?
                .as_array()
                .context("節點應回傳陣列")?
                .len()
                == 2)
        })
        .await?;
    }
    eventually("其他節點的 pool 清空", || async {
        Ok(get(&client, &format!("{n3}/poolList")).await? == json!([]))
    })
    .await?;

    // 從節點 3 查詢，還原的檔案跟原本一樣。
    let hits: Vec<FileHit> = serde_json::from_value(
        get(&client, &format!("{n3}/queryBlockByName?queryName=Miles")).await?,
    )?;
    assert_eq!(hits.len(), 1);
    assert_eq!(read_hit(&hits[0])?, file);

    // 三個節點的最新區塊一樣。
    let mut tips = Vec::new();
    for node in [&n1, &n2, &n3] {
        tips.push(
            get(&client, &format!("{node}/")).await?["latestHash"]
                .as_str()
                .context("缺少 latestHash")?
                .to_owned(),
        );
    }
    assert!(tips.iter().all(|t| *t == tips[0]), "{tips:?}");
    Ok(())
}

#[tokio::test]
async fn a_late_node_catches_up() -> Result<()> {
    let chain_key = ChainKey::generate()?;
    let (n1, s1) = start_node(&chain_key).await?;
    let client = reqwest::Client::builder().build()?;

    // 節點 1 先自己挖兩個區塊（用 core 的 API 放一筆紀錄再出塊）。
    for i in 0..2 {
        let public_key = chain_key.public_hex();
        let upload = Upload {
            file: b"x",
            certificate_owner: "Late",
            cer_level: CerLevel::None,
            unit_name: "unit",
            timestamp: i,
        };
        let data = prepare_upload(upload, &Wallet::generate()?, &public_key)?;
        post(
            &client,
            &format!("{n1}/addData"),
            serde_json::to_value(&data)?,
        )
        .await?;
        post(&client, &format!("{n1}/mineBlock"), json!({})).await?;
    }

    // 節點 2 晚加入：連上之後先問最新區塊，發現落後，再要整條鏈。
    let (n2, s2) = start_node(&chain_key).await?;
    peers::connect(s2, ws(&n1)).await?;
    eventually("節點 2 補齊整條鏈", || async {
        Ok(get(&client, &format!("{n2}/blocks"))
            .await?
            .as_array()
            .context("節點應回傳陣列")?
            .len()
            == 3)
    })
    .await?;
    assert_eq!(s1.peer_addresses().len(), 1);
    Ok(())
}
