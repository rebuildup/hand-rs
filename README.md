# hand-rs

手と前腕の動きを映像に使うための Rust ライブラリです。手首と指の連動や皮膚の変形を計算し、関節の座標と三角形メッシュを返します。

![指を順に曲げる右手。左から無地の立体、皮膚に沿う等高線、点群](docs/hand-renderers.webp)

同じ手を左から立体、等高線、点群で描いた例です。等高線は変形前の座標を使うため、指を曲げても皮膚の同じ場所を通ります。[描画コード](tools/showcase.py) · [GLSL](shaders/hand.frag) · [WGSL](shaders/hand.wgsl)

## まず動かす

開発版は `release-0-10-0` にあります。Rust と Cargo があれば、指先の軌跡を SVG に書き出せます。

```sh
git clone --branch release-0-10-0 https://github.com/rebuildup/hand-rs.git
cd hand-rs
cargo run --release --locked --offline --example paths > fingers.svg
```

`fingers.svg` をブラウザで開くと、親指から小指までの軌跡が5色で表示されます。[サンプルの指令](examples/paths.rs) を変えると、軌跡も変わります。

| やりたいこと | 入口 |
| --- | --- |
| タイピングやペン回しを再生し、視点や姿勢を変える | [ブラウザデモの起動と操作](docs/viewer.md) |
| Blender で手の動きに照明やカメラを付ける | [GLB の書き出し](docs/rendering.md#glb) |
| C・C++ や Python から手を動かす | [共有ライブラリの使い方](docs/rendering.md#c-と-python) · [C の例](examples/native.c) |
| 自分のレンダラーに頂点を渡す | [頂点形式とシェーダー](docs/rendering.md#頂点とシェーダー) |

## Rust に組み込む

`Cargo.toml` の `[dependencies]` に追加します。クレート名は `hand-motion` です。

```toml
hand-motion = { git = "https://github.com/rebuildup/hand-rs", branch = "release-0-10-0" }
```

両手でタイピングする動きから、開始後 0.57 秒の左手を取り出す例です。

```rust
use hand_motion::render::{Clip, Model, Side};

fn main() {
    let model = Model::default();
    let frame = model.sample(Clip::Typing, 0.57).unwrap();
    let left = frame.hand(Side::Left).unwrap();

    let [x, y, z] = left.joints[1][3]; // 人差し指の指腹中心
    println!("({x:.2}, {y:.2}, {z:.2}) mm");
}
```

この例では `(-28.89, 1.72, 14.42) mm` と表示されます。連続して描くときは `Model` を使い回し、`sample` に秒単位の時刻を渡します。`left.vertex_bytes()` と `left.index_bytes()` からは GPU に転送できるデータを取得できます。

[11種類の動きと座標系](docs/rendering.md#時間と座標) · [手首や指を自分で動かす](docs/rendering.md#入口を選ぶ) · [描画と書き出しの検証結果](results/rendering.md)

## モデルと制約

握るときは手のひらがくぼみ、親指の付け根の回転に合わせて母指球としわの形が変わります。ペン回しでは、指先の動きからペンにかかる力を計算します。標準条件で一回転して受け取れますが、[元の持ち位置への復帰](https://github.com/rebuildup/hand-rs/issues/3) は未完成です。圧力や筋力はアニメーション用の推定値です。

[骨格と皮膚](docs/model.md) · [運指と道具の接触](docs/dexterity.md) · [ペンの力学](docs/drive.md) · [映像の再生成](docs/production.md) · [設計目標](docs/design.ja.md)

## 出典と利用条件

[手の表面](notices/mesh.md) は Blender Studio とコミュニティの Human Base Meshes（CC0）、[骨・筋腱のデータとその可視化](notices/anatomy.md) は BodyParts3D © DBCLS（CC BY-SA 2.1 Japan）に基づきます。[glam](notices/glam-MIT.txt) は MIT ライセンスです。ライブラリ本体のライセンスは未指定です。
