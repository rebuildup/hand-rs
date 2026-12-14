# 0.10.0 描画APIの検証

[仕様](../docs/rendering.md) · [Issue #8](https://github.com/rebuildup/hand-rs/issues/8) · 基準 0757089 · 開発方針の確認時点 rebuildup/aude-skills v0.17.1 (a62e7fe6925d562abbb9c050d168265e5b6a9a3f)

Linux x86_64、Rust 1.100.1。既存のモデルを各描画環境で再利用するための検査。動きの自然さや実測の正確さを再評価するものではない。

| 検査 | 結果 |
| --- | --- |
| Rust release、全機能 | 31テストと1件のドキュメントテストが成功。左右の符号付き体積、全11種類の終端、入力範囲、再シーク、バッファ形式、荷重を含む |
| 別プロジェクトの依存 | Rust の path 依存で Wave 1.05秒 Preview。頂点675,600バイト、三角形インデックス405,312バイトが Python 経由の出力と一致 |
| C11 | Linux共有ライブラリ。独立した2ハンドル、左右取得、姿勢入力、失敗後の保持、破棄を確認 |
| GLSL | Mesa llvmpipe、EGL。1回のサンプルから3表示を描画。1440×660、24 fps、96フレーム |
| WGSL | Chromium のソフトウェア WebGPU。256×256で描画し検証エラーなし、アルファ255が13,878画素 |
| Blender 4.3.2 | Wave の4秒を12 Hzで出力。基準形状と48個のモーフ、16,890頂点。24 fpsで0→42コマの最大頂点移動は117.2 mm。Typing 0.57秒は左右2メッシュ |
| SVG | 自作の指令で5本の独立したパス、各121点。座標は全点が表示領域内 |

## 既存の書き出しとの差

Studio、シワ量1で既存の補正後の座標と比較。誤差は XYZ 成分ごとの最大絶対差。既存の握り・対立・ペンは0.8系のデータ、運指は0.9系のデータを使用した。

| 演技 | フレーム数 | ネイティブAPIの最大差 mm |
| --- | ---: | ---: |
| 握り、対立 | 各121 | 0.00001526 |
| ペン | 189 | 0.00002289 |
| タイピング | 201 | 0 |
| 筆記、スマホ、ピアノ、パッド、ミキサー、ウェーブ | 各121 | 0 |

既存WASMの比較も成功。両手打鍵は差0、追加6演技の頂点は最大0.00000191 mm、ペンの順動力学での頂点は最大0.00000048 mm。旧ペン、内部アトラス、前腕、握り、対立も従来の判定を通過した。WindowsとmacOSの共有ライブラリ、実GPUでの性能、ストア公開は未検証。ソースコード全体のライセンスは未指定。アセットの出典は notices に記載。

## 再実行

```sh
cargo fmt --check
cargo clippy --all-targets --all-features --offline --locked -- -D warnings
cargo test --release --all-features --locked --offline
cargo build --release --offline --locked --features native
cargo build --release --offline --locked --target wasm32-unknown-unknown
python tools/check_webgpu.py "$CHROMIUM"
python tools/check_native.py "$LEGACY" "$STUDIES"
node tools/check.mjs "$LEGACY" "$STUDIES/typing"
node tools/check_studies.mjs "$STUDIES"
node tools/check_live.mjs "$LEGACY/live"
```

CHROMIUM は Playwright から起動する検証用実行ファイル。LEGACY は study、turn、atlas、gestures、thumb、live の既存出力、STUDIES は typing と30 fpsの6演技の既存出力を格納したディレクトリ。比較用データはリポジトリに含めない。C・GLB・GLSL・SVGの実行は仕様に記載。
