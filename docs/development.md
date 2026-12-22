[回到 README](../README.md)

# 架構和開發

## 架構

```mermaid
flowchart LR
    subgraph core["src/core：教材本體（Rust library）"]
        direction TB
        C1["hash / block / chain / pow"] --> C2["wallet / transaction / ledger / mempool / miner"]
        C2 --> C3["p2p / node / consensus / sim"]
        C3 --> C4["filechain"]
    end
    core --> node["src/node：節點程式<br/>axum HTTP API + websocket"]
    core --> wasm["src/wasm：wasm-bindgen"]
    wasm --> web["src/web：React + Tailwind 網頁"]
    node <-->|"websocket：4 種訊息"| node2["其他節點"]
    web -->|"HTTP API（FileChain 真的節點模式）"| node
```

`src/core` 不碰網路、也不讀系統時鐘（時間由呼叫的人傳進來），所以同一份程式可以跑在節點程式、瀏覽器和測試裡。
節點的邏輯（收到訊息要回什麼、要廣播什麼）也在 core 裡，`src/node` 只負責把訊息真的送出去。

## 專案結構

```text
.
├── Cargo.toml              Rust workspace
├── docker-compose.yml      3 個節點 + 網頁
├── docs/
│   ├── chapters/           九章教材
│   ├── original-project.md 跟 2018 年原本專案的對應
│   └── images/             封面、截圖、範例圖片（自己做的）
└── src/
    ├── core/               教材本體：每章一個 module、examples/、tests/
    ├── node/               節點程式（axum + websocket）
    ├── wasm/               把 core 編成 WebAssembly
    └── web/                React + Tailwind 互動網頁
```

## 開發

Rust（core、節點）：

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace      # 每章的邏輯、練習解答、3 個節點的整合測試
```

網頁要先把 core 編成 WebAssembly。需要 `rustup target add wasm32-unknown-unknown` 和版本跟 `Cargo.lock` 一樣的 `wasm-bindgen-cli`（`src/web/scripts/build-wasm.sh` 會檢查並告訴你要裝哪一版）：

```sh
cd src/web
npm ci
npm run wasm      # 輸出到 src/web/src/wasm-pkg/
npm test          # vitest：核心綁定、FileChain 流程、模擬網路、每一頁
npm run dev       # http://localhost:5173
```

對真的節點跑端對端測試：先 `docker compose up -d`，再 `NODE_URLS=http://localhost:3001,http://localhost:3002,http://localhost:3003 npm run test:e2e`。

CI（GitHub Actions）會跑以上全部，另外用 docker compose 起 3 個節點，檢查每個 API、跑網頁的端對端測試和命令列客戶端。
