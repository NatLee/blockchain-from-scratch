<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-dark.png">
    <img src="docs/images/hero-light.png" alt="blockchain-from-scratch：從零開始用 Rust 寫一條區塊鏈。三個串在一起的區塊，hash 開頭都有 0000；右邊是 cargo run --example ch01-hash 和 docker compose up --build 兩個指令；下面是九章的學習路線：雜湊、區塊、鏈、挖礦、簽章、mempool、P2P、共識、FileChain">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/NatLee/blockchain-from-scratch/actions/workflows/ci.yml"><img src="https://github.com/NatLee/blockchain-from-scratch/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/Rust-2024_edition-orange?logo=rust" alt="Rust 2024 edition">
  <img src="https://img.shields.io/badge/WebAssembly-瀏覽器裡跑-654ff0?logo=webassembly&logoColor=white" alt="WebAssembly">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="License: MIT"></a>
</p>

**blockchain-from-scratch** 是一份從零開始寫區塊鏈的教材。九個章節，從雜湊一路做到會廣播、會分岔、會自己收斂的 P2P 網路，最後做出一個檔案存證系統（FileChain）。

每一章都有可以跑的 Rust 程式、測試和「動手做」的練習；互動網頁把同一份 Rust 程式編成 WebAssembly，讓你在瀏覽器裡直接看到雪崩效應、挖礦、竄改偵測和分岔。

**適合誰**：寫過一點程式、想搞懂區塊鏈底層到底在做什麼的人。剛學 Rust 也可以：程式註解會說明所有權、借用和 async 這些 Rust 特有的地方。不需要密碼學背景。

## 互動網頁

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/images/screenshots/chain-tampered.png"><img src="docs/images/gallery/chain-tampered.webp" alt="區塊和鏈頁：區塊 1 的內容被改成 Alice 付給 Bob 1000 元，區塊 1 變紅色、顯示 data_hash 對不上內容，後面的區塊變黃色" width="100%"></a>
      <br><b>竄改一個區塊</b><br>它的 hash 對不上，後面的區塊也全部不能相信
    </td>
    <td width="50%" valign="top">
      <a href="docs/images/screenshots/network-double-spend.png"><img src="docs/images/gallery/network-double-spend.webp" alt="網路和分岔頁：四個節點跑完雙重支付示範後都在高度 3，記錄裡寫著換到工作量比較多的鏈" width="100%"></a>
      <br><b>讓網路斷成兩邊</b><br>各自出塊，重新接上後換到工作量比較多的鏈
    </td>
  </tr>
</table>

網頁上的每個示範都直接執行教材的 Rust 程式，全部在瀏覽器裡跑。

## 怎麼開始

三種方式，挑一個：

1. **用互動網頁**：`docker compose up --build`，打開 <http://localhost:8080>。不想裝 Docker 的話，見[開發](docs/development.md#開發)用 `npm run dev`。
2. **跑每一章的範例**：[安裝 Rust](https://www.rust-lang.org/tools/install)（1.89 以上）之後：

   ```sh
   git clone https://github.com/NatLee/blockchain-from-scratch.git
   cd blockchain-from-scratch
   cargo run --example ch01-hash
   ```

3. **起一個 3 節點的網路**：`docker compose up --build`，3 個節點在 `localhost:3001`、`3002`、`3003`，見 [3 個節點的網路](docs/network.md#3-個節點的網路)。

建議的讀法：照章節順序讀 [`docs/chapters/`](docs/chapters/)，每章讀完跑那一章的範例、打開對應的網頁玩一下，再做「動手做」。

## 學習路線

| 章 | 主題 | 你會學到 | 程式 | 範例 |
|---|---|---|---|---|
| 1 | [雜湊](docs/chapters/01-hash.md) | SHA-256、雪崩效應 | [`hash.rs`](src/core/src/hash.rs) | `ch01-hash` |
| 2 | [區塊](docs/chapters/02-block.md) | 標頭和內容、創世區塊 | [`block.rs`](src/core/src/block.rs) | `ch02-block` |
| 3 | [鏈和竄改偵測](docs/chapters/03-chain.md) | 改一個區塊，後面全部對不上 | [`chain.rs`](src/core/src/chain.rs) | `ch03-chain` |
| 4 | [工作量證明和難度](docs/chapters/04-proof-of-work.md) | 挖礦、難度調整、累積工作量 | [`pow.rs`](src/core/src/pow.rs) | `ch04-pow` |
| 5 | [金鑰、簽章和交易](docs/chapters/05-signatures.md) | Ed25519 簽章、轉帳交易 | [`wallet.rs`](src/core/src/wallet.rs)、[`transaction.rs`](src/core/src/transaction.rs) | `ch05-signature` |
| 6 | [mempool 和出塊](docs/chapters/06-mempool.md) | 帳本、雙重支付、出塊獎勵 | [`ledger.rs`](src/core/src/ledger.rs)、[`mempool.rs`](src/core/src/mempool.rs)、[`miner.rs`](src/core/src/miner.rs) | `ch06-mempool` |
| 7 | [P2P 節點和廣播](docs/chapters/07-p2p.md) | 四種訊息、轉傳、補齊鏈 | [`p2p.rs`](src/core/src/p2p.rs)、[`node.rs`](src/core/src/node.rs)、[`src/node`](src/node/) | `ch07-p2p` |
| 8 | [分岔和共識](docs/chapters/08-consensus.md) | 累積工作量、重組、雙重支付 | [`consensus.rs`](src/core/src/consensus.rs) | `ch08-fork` |
| 9 | [FileChain](docs/chapters/09-filechain.md) | 壓縮、混合加密、簽章、上鏈、查詢、驗證等級 | [`filechain.rs`](src/core/src/filechain.rs) | `ch09-filechain` |

範例用 `cargo run --example <名稱>` 執行；挖礦的章節加 `--release` 會快很多。每章的「動手做」解答都在 [`src/core/tests/exercises.rs`](src/core/tests/exercises.rs)，而且有測試。

## 文件

| 文件 | 內容 |
|---|---|
| [九章教材](docs/chapters/) | 上面學習路線的每一章 |
| [3 個節點的網路和 HTTP API](docs/network.md) | 用 Docker 或 `cargo` 起節點、FileChain 連真的節點、環境變數、每個 API、金鑰怎麼產生 |
| [架構和開發](docs/development.md) | 程式怎麼分工、專案結構、測試、編譯 WebAssembly |
| [跟 2018 年原本專案的對應](docs/original-project.md) | 原本的功能都到哪裡去了、刻意改變的行為 |

> [!WARNING]
> 這是教材，不是可以上線的區塊鏈。節點沒有登入，任何網頁都可以呼叫它的 API，不要把它開在公開的網路上。

## 跟原本的專案和致謝

這個 repo 原本是 2018 年的課堂專案 `SW-Project01`，由 NatLee 和 [acute0203](https://github.com/acute0203) 一起完成：一個 Django 圖片上傳網站，加上參考 [koshikraj/pynaivechain](https://github.com/koshikraj/pynaivechain)（Apache-2.0，[lhartikk/naivechain](https://github.com/lhartikk/naivechain) 的 Python 版）改寫的區塊鏈節點。
FileChain 的客戶端流程、`cerLevel` 驗證等級和「Mine Block」按鈕都是 acute0203 做的，第 9 章就是從這個設計出發。

2026 年改寫成這份教材：程式是用 Rust 從頭重寫的，沒有沿用原本的程式碼；原本的每個功能都還在，對照和刻意改變的行為見 [跟 2018 年原本專案的對應](docs/original-project.md)。

## 授權

[MIT](LICENSE)
