# hand-rs

映像制作のための右手と前腕のアニメーションライブラリです。関節の連動、母指球と皮膚の変形、ペンとの接触を Rust で計算し、同じコアを WebAssembly と Blender 用の書き出しに使います。

現在の開発版は [release-0-6-0](https://github.com/rebuildup/hand-rs/tree/release-0-6-0) です。正式リリース前のため、ソースと検証結果は開発ブランチにあります。

```sh
git clone --branch release-0-6-0 https://github.com/rebuildup/hand-rs.git
cd hand-rs
cargo test --release --locked --offline
```

- [ビルドと映像の書き出し](https://github.com/rebuildup/hand-rs/blob/release-0-6-0/README.md)
- [設計と目標](https://github.com/rebuildup/hand-rs/blob/release-0-6-0/docs/design.ja.md)
- [標準動作の検証結果と制約](https://github.com/rebuildup/hand-rs/blob/release-0-6-0/results/verification.md)
- [モデルの出典と利用条件](https://github.com/rebuildup/hand-rs/tree/release-0-6-0/notices)
