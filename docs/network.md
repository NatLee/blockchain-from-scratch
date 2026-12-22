[回到 README](../README.md)

# 3 個節點的網路和 HTTP API

FileChain 頁可以連到「瀏覽器裡的節點」，也可以連到 docker compose 起的真的節點：

![FileChain 頁：連到真的節點 http://localhost:3001，上傳範例證書圖片後出塊，用名稱 Miles 查到圖片，顯示雜湊相符和驗證單位 AMERICA](images/screenshots/filechain-search.png)

## 3 個節點的網路

```sh
docker compose up --build
```

會起 3 個節點和網頁：

| 服務 | 網址 | 說明 |
|---|---|---|
| node1 | <http://localhost:3001> | |
| node2 | <http://localhost:3002> | 啟動時連 node1（`PEERS=ws://node1:3001`） |
| node3 | <http://localhost:3003> | 啟動時連 node1、node2 |
| web | <http://localhost:8080> | 互動網頁 |

port 被占用時可以換：`NODE1_PORT=13001 WEB_PORT=18080 docker compose up --build`。3 個節點共用一把 FileChain 的鏈金鑰（存在 docker volume `chain-key`），跟原本的專案一樣，從任何節點都查得到解密後的檔案。

試幾個 API：

```console
$ curl http://localhost:3001/peers
["172.27.0.4:48042","172.27.0.5:47314"]

$ curl http://localhost:3003/getPublicKey
{"public_key":"541d5be819136cf2a4ba37bd5420a79c50d9d841070c58b92b4749cd51c6db35"}

$ curl -X POST http://localhost:3002/mineBlock
{"status":false,"message":"No data can be packed into block"}
```

pool 是空的時候不出塊（沿用原本 API 的規則）。上傳檔案要先壓縮、加密、簽章，用網頁的 FileChain 頁，或用命令列客戶端（原本 notebook 的流程）：

```sh
cargo run -p chain-node --example ch09-client -- http://localhost:3001 docs/images/samples Low AMERICA
```

不用 Docker 也可以直接跑節點，環境變數跟原本的專案一樣：

```sh
PORT=3001 cargo run -p chain-node
PORT=3002 PEERS=ws://localhost:3001 cargo run -p chain-node
```

| 環境變數 | 預設 | 說明 |
|---|---|---|
| `PORT` | `3001` | HTTP API 和 websocket 的 port |
| `PEERS` | （空） | 啟動時要連的節點，用逗號分隔，例如 `ws://localhost:3001,ws://localhost:3002` |
| `CHAIN_KEY_FILE` | `data/chain-key.hex` | FileChain 鏈金鑰的位置，不存在就產生一把 |
| `INITIAL_DIFFICULTY` | `16` | 第 1 個區塊的難度；同一個網路的節點要一樣 |
| `BIND` | `0.0.0.0` | 要聽的網路介面 |

## HTTP API

原本的 8 個 API 都在，路徑和參數都沒變：

| 方法 | 路徑 | 做什麼 |
|---|---|---|
| `GET` | `/blocks` | 整條鏈 |
| `POST` | `/mineBlock` | 把 pool 打包成新區塊（做工作量證明）；pool 是空的回 `{"status": false, "message": "No data can be packed into block"}` |
| `GET` | `/peers` | 連線中的節點 |
| `POST` | `/addPeer` | 連到新的節點：`{"peer": "ws://localhost:3002"}` |
| `POST` | `/addData` | FileChain：上傳一筆檔案存證（`base64Data`、`signature`、`public_key`、`certificateOwner`、`fileHash`、`cerLevel`、`unitName`、`timestamp`） |
| `GET` | `/queryBlockByName?queryName=…` | FileChain：用名稱查檔案，回傳解密後的檔案和驗證過的單位 |
| `GET` | `/poolList` | 還沒上鏈的交易（mempool） |
| `GET` | `/getPublicKey` | FileChain：鏈的加密公鑰 |

新增的：`POST /addTransaction`（任何簽好的交易，例如轉帳）、`GET /balances`（餘額），以及 `GET /`（節點資訊；websocket 請求則升級成節點之間的連線，跟原本一樣用 `/`）。
跟原本的格式不一樣的地方（例如 `/queryBlockByName` 的回應），見 [跟 2018 年原本專案的對應](original-project.md)。

> 這是學習用的節點：沒有登入，任何網頁都可以呼叫它的 API（CORS 全開，方便網頁連到你電腦上的節點）。不要把它開在公開的網路上。

## 金鑰和安全

- 節點的金鑰都在執行時產生：礦工錢包每次啟動產生一把（只在記憶體裡），FileChain 的鏈金鑰第一次啟動時產生並存檔。repo 裡沒有、也不應該有任何私鑰；`.gitignore` 擋住了 `data/`、`*.hex`、`*.pem`、`*.key`、`.env`。
- 密碼學全部用維護中的 crate：`sha2`、`ed25519-dalek`、`x25519-dalek`、`hkdf`、`aes-gcm`，沒有自己實作。
- 這是教材，不是可以上線的區塊鏈：沒有持久化（節點重啟後鏈就清空，跟原本的專案一樣）、沒有手續費、沒有防止大量垃圾交易的機制。
