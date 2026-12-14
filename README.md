# hand-rs

手と前腕の動きを映像に使うための Rust ライブラリです。タイピングや筆記など11種類の動きから、好きな時刻の手を取り出せます。手首や指を自分で動かして、形や軌跡を描くこともできます。

**[操作デモをダウンロード](https://github.com/rebuildup/hand-rs/raw/refs/tags/v0.10.1/demo/hand-motion.zip)** · [操作ガイド](docs/viewer.md) · [v0.10.1 リリースノート](docs/releases/v0.10.1.md) · [Rust API](docs/rendering.md)

![タイピングを3視点で同期再生。左は両手、右上は右手、右下は左手。押したキーがオレンジに変わる](docs/motion/typing.webp)

左は両手の動き、右上と右下はそれぞれ右手と左手の指先です。デモでは「次の打鍵」で止めて、押したキーが沈む深さと、隣の指が次の打鍵に備える様子を見比べられます。

ZIP を展開し、**`hand-motion.html`** をブラウザで開いてください。WebGL 2 と WebAssembly に対応していれば、ビルドもサーバーも不要です。

## 指先と道具の動きを合わせる

![左から、ペンで線を引く、スマホを2本指で拡大する、ピアノで和音を弾く](docs/motion/tasks.webp)

左から筆記、スマホ、ピアノ。ペンが紙を離れる瞬間や、和音を押さえる指の形を「3視点」で確認できます。「道具を表示」を外すと手だけを観察できます。[手の動きを GLB で Blender に渡す](docs/rendering.md#glb)

## 立体と影を見比べる

![親指のまわりでペンを一回転させる動き。同じフレームの立体とシルエット](docs/motion/pen.webp)

ペン回しを0.4倍速で再生しています。「表示比較」では、指からペンに加わる力と、影にしたときの輪郭も見られます。摩擦係数を0.52から0.20に下げると、同じ指の動きでもペンを取りこぼします。[接触の計算と限界](docs/drive.md)

## 骨から皮膚まで動きを追う

![前腕と指の屈伸。左から骨格、骨格と筋腱、皮膚](docs/motion/anatomy.webp)

「前腕」や「握り」で「表示比較」を選ぶと、表面と内部を同じ角度で回せます。筋肉を一つ選んで、指を曲げたときに腱がどこを通るかも確認できます。

骨・筋腱の形状とその可視化は [BodyParts3D © DBCLS](notices/anatomy.md) を加工したものです（[CC BY-SA 2.1 Japan](https://creativecommons.org/licenses/by-sa/2.1/jp/)）。

## 同じ動きを別の表現に使う

![指のウェーブを無地の立体、等高線、点群で同時に描く](docs/motion/styles.webp)

左から立体、等高線、点群。中央の線は変形前の座標を使うため、指を曲げても皮膚の同じ場所を通ります。点群は OpenGL の作例です。[描画コード](tools/showcase.py) · [GLSL](shaders/hand.frag) · [WGSL](shaders/hand.wgsl)

## Rust で指先の軌跡を描く

Rust と Cargo があれば、指先の軌跡を SVG に書き出せます。

```sh
git clone --branch v0.10.1 https://github.com/rebuildup/hand-rs.git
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
hand-motion = { git = "https://github.com/rebuildup/hand-rs", tag = "v0.10.1" }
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

## ライセンスと素材の出典

hand-rs のコードと付属ドキュメントは [MIT ライセンス](LICENSE) で配布しています。操作デモの ZIP にもライセンス本文と各素材の出典を同梱しています。

| 同梱物 | 出典と利用条件 |
| --- | --- |
| 手の表面 | [Human Base Meshes](notices/mesh.md)（Blender Studio とコミュニティ、CC0 1.0） |
| 骨・筋腱のデータとその可視化 | [BodyParts3D](notices/anatomy.md)（© DBCLS、[CC BY-SA 2.1 Japan](https://creativecommons.org/licenses/by-sa/2.1/jp/)） |
| Rust の依存ライブラリ | [glam](notices/glam-MIT.txt)（MIT） |
