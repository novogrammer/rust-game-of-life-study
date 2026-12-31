# Rustネイティブの実行時プロファイル

この文書は、update内での添字共有を導入する前の実装の調査記録。
現在の更新方式は [仕様](spec.md)、採用判断は [比較実験](experiments/native-index-sharing.md) を参照する。
変更後の再計測は [添字共有後のプロファイル](native-profile-shared.md) に記録する。

## 結果

採用中の `rem_euclid` 版について、**Instruments Time Profilerで実際の実行中のスタックを2回サンプリングした**。
生成コードの比較や総実行時間だけからの推定とは区別する。

重い箇所は [`Grid::count_neighbors`](../wasm/src/grid.rs) 配下の近傍計算で、
更新処理のサンプルの約86%を占め、2回とも同じ傾向だった。
調査・改善の最初の対象は、周囲8セルの取得、座標・添字の計算、近傍ループを含むこの経路。

座標変換や `rem_euclid` にもサンプルは集まるが、剰余だけが処理の大半を占めるという結果ではない。
ルール判定の `next_state` や次世代への書き込みは、それぞれ約5%、約3%で、近傍計算より優先度が低い。

本体のソースと設定は変更していない。改善案の実装・採用は今回の対象外。

## 対象と環境

| 項目 | 条件 |
| --- | --- |
| 対象コミット | `c37633a401d34dd4d5d76431c66cc1b6830bf72f` |
| 対象テスト | `board::tests::update_many_benchmark` |
| 実装 | 各軸で `rem_euclid` を使う現在の `calc_index` |
| 盤面・初期配置 | 128×128・グライダー |
| ウォームアップ | 100世代 |
| 計測する更新回数 | 10,000世代、Rust内の `update_many` |
| コンパイラー | rustc 1.101.0 / LLVM 23.1.8 |
| ターゲット | aarch64-apple-darwin |
| OS | macOS 27.3.1（26C91、記録内の情報） |
| ツール | Xcode / Instruments 27.2（27B52）、Time Profiler |
| 最初の記録内日時 | 2026-12-31T10:12:24.411+09:00 |
| サンプリング設定 | 1,000µs間隔、実行中のスレッド、待機スレッドは対象外 |

リリース最適化を有効にし、プロファイル専用のビルドにのみデバッグ情報とフレームポインターを追加した。
`Cargo.toml` は編集せず、環境変数で指定した。ビルド先も一時ディレクトリに分けた。
[Cargoのプロファイル設定](https://doc.rust-lang.org/cargo/reference/profiles.html) を利用している。

```sh
CARGO_TARGET_DIR=<profile-dir>/target \
CARGO_PROFILE_RELEASE_DEBUG=2 \
CARGO_PROFILE_RELEASE_SPLIT_DEBUGINFO=packed \
RUSTFLAGS='-C force-frame-pointers=yes' \
cargo test --offline --release --no-run --manifest-path wasm/Cargo.toml --message-format=json
```

`--message-format=json` が返すテスト実行ファイルを `<test-binary>` として、次を2回実行した。
各回は新しいプロセス・新しい盤面で、並列には計測していない。
10秒は記録の上限であり、テストの終了に合わせて記録も終了した。

```sh
xcrun xctrace record --template 'Time Profiler' \
  --output <profile-dir>/run-1.trace --time-limit 10s \
  --target-stdout <profile-dir>/run-1-stdout.txt \
  --launch -- <test-binary> update_many_benchmark --ignored --nocapture --test-threads=1
```

## 集計方法

`xctrace export` で `time-profile` テーブルをXMLに書き出した。
このテーブルは、サンプルごとに時点・実行中スレッド・スタック・重みを持つ。
各サンプルの重みは1msだが、「その命令を1ms実行した」という意味ではない。

分母は、スタックに `Board::update` を含むサンプルの重みの合計。
起動・テストランナーなどのサンプルは分母から外した。
プロファイラーはプロセス全体を記録しており、アプリ側へ開始・終了マーカーを追加していないため、
この更新サンプルにはウォームアップ100世代も含まれる。

- **Inclusive**：その関数をスタックに含むサンプル。呼び出し先やインライン化された処理を含む。
- **Self**：スタックの最内側として、その関数に帰属したサンプル。
- 同じサンプルに複数の関数が含まれるため、Inclusiveの各行は足し合わせない。
- インライン化された関数もDWARF情報で表示される。表示名があることは、実際の関数呼び出しが残っている証拠ではない。

## 取得結果

| 項目 | 1回目 | 2回目 |
| --- | --- | --- |
| 任意計測テスト | 成功 | 成功 |
| テストが出力した `totalMs` | 1338.520083 | 1421.513166 |
| テストが出力した `msPerUpdate` | 0.133852008 | 0.142151317 |
| プロセス全体のサンプル数 | 1356 | 1371 |
| `Board::update` を含むサンプル数 | 1351 | 1370 |

これらはプロファイル専用ビルドを、プロファイラーの下で実行した際の出力。
通常のリリースビルドで取得した [計測の基準値](benchmark.md) は置き換えない。
サンプル重みは統計上の値なので、テストの壁時計による計測時間と一致することも要求しない。

### Inclusive：重い経路

分母は各回の更新サンプル。括弧内の重みも、正確な実行時間ではなくサンプルの集計値。

| 処理 | 1回目 | 2回目 |
| --- | --- | --- |
| `Grid::count_neighbors` | **85.64%（1157ms相当）** | **85.91%（1177ms相当）** |
| `Grid::get` | 45.60%（616ms相当） | 50.29%（689ms相当） |
| `Grid::calc_index` | 19.02%（257ms相当） | 22.19%（304ms相当） |
| `i32::rem_euclid` | 11.25%（152ms相当） | 14.31%（196ms相当） |
| `next_state` | 5.11%（69ms相当） | 4.74%（65ms相当） |
| `Grid::set` | 3.03%（41ms相当） | 2.55%（35ms相当） |

`get` は近傍セルと現在セルの両方の取得を含む。
`calc_index`・`rem_euclid` はさらにその配下などに含まれるため、上記は独立した費用ではない。

### Self：サンプルの帰属先

| 帰属先 | 1回目 | 2回目 |
| --- | --- | --- |
| `count_neighbors` 自身 | 36.49% | 33.21% |
| `slice::index`（配列読み出しの経路） | 17.32% | 17.23% |
| `rem_euclid` | 11.25% | 14.31% |
| `Grid::get` 自身 | 9.25% | 10.88% |
| `calc_index` 自身 | 7.77% | 7.88% |
| `RangeInclusive::next` | 4.96% | 4.23% |
| `Board::update` 自身 | 4.81% | 4.96% |

全項目とソース位置別の集計は [native-summary.json](profiles/native-summary.json) に保存している。
上表は主な項目の抜粋であり、ソース行の表示は最適化による命令の移動・共有の影響を受ける。

## ソース・生成命令との照合

- [`grid.rs`](../wasm/src/grid.rs) の `count_neighbors`、特に `count += self.get(...)` の位置に多くのサンプルが帰属した。
- 読み出し経路には、座標からの添字計算、境界を確認する `cmp` / 条件分岐、セルの `ldrb` が存在する。
- `rem_euclid` には `sdiv` / `msub` と負数補正の命令が存在し、近傍ループには反復制御も残る。
- [`board.rs`](../wasm/src/board.rs) の `next_state` と `pong` への書き込みは、近傍計算ほどサンプルが多くない。

確認に使った、プロファイル対象バイナリーの逆アセンブル抜粋 `native-hot-disassembly.txt` は、
後述のプロジェクト外のローカル保管先に保存した。
ソース位置・関数名との照合用であり、命令ごとのCPUサイクルを測ったものではない。
特に `slice::index` の約17%を「境界チェックだけで17%」「チェックを外せば17%高速化」と解釈してはいけない。
同様に、`rem_euclid` の帰属率を整数除算命令だけの実行時間とは解釈しない。

## 次に調べる対象

1. 最も大きい近傍計算を対象に、行・隣接セル間で重複する座標変換や添字計算を減らせるか調べる。
2. セル取得、添字計算、ループ制御をまとめて比較し、剰余のソース上の回数だけで採用判断しない。
3. `next_state` や `swap` の調整は後回しにする。今回の結果からは優先する根拠が弱い。
4. 変更を試す場合は、一時コピーで正しさとネイティブの速度を確認した後、Wasmでも比較する。

これらは今後の調査案であり、今回実装した変更ではない。

## 保存データと再集計

Gitには、この調査結果のMarkdownと [関数・ソース位置別の集計](profiles/native-summary.json) を残す。
集計JSONの `input` は、以下のローカル保管先にあるXMLのファイル名。

XMLエクスポート2件、テスト出力2件、逆アセンブル抜粋、対象ソースのSHA-256、
集計スクリプトはプロジェクト外へ移し、Gitの管理対象に含めない。
取得した環境でのローカル保管先は次のとおり。

```text
/Users/novo/Documents/aptanastudio3workspace/rust-game-of-life-study-artifacts/native-profile-2026-12-31/
```

この保管先は取得した環境固有で、リポジトリをcloneしても付属しない。
その環境では次のコマンドで再集計できる。別の場所に保管した場合は、変数のパスを置き換える。

```sh
PROFILE_ARTIFACT_DIR=/Users/novo/Documents/aptanastudio3workspace/rust-game-of-life-study-artifacts/native-profile-2026-12-31
python3 "$PROFILE_ARTIFACT_DIR/summarize-native-profile.py" \
  "$PROFILE_ARTIFACT_DIR/native-run-1.xml.gz" "$PROFILE_ARTIFACT_DIR/native-run-2.xml.gz"
```

元のInstruments `.trace` とバイナリー・dSYMは、取得時の一時ディレクトリ
`/tmp/life-native-profile-pjin98bs/` にある。一時ディレクトリの存続には依存せず再集計できるよう、
XMLと集計スクリプトは上記のローカル保管先に移している。

## 限界と実施範囲

- 1,351 / 1,370件の更新サンプルで、重い経路の傾向を確認した。小さい差や短い処理の厳密な比較には不足する。
- このTime Profiler調査ではCPUの分岐予測ミス・キャッシュミス・命令ごとのサイクル数は測っていない。後続の [CPUカウンター調査](native-cpu-counters.md) で分岐予測ミスとL1データキャッシュ・TLBミスを取得したが、命令ごとの遅延原因は未確定。
- デバッグ情報とフレームポインターの指定は、最適化・コード配置などに影響し得る。通常ビルドと同一バイナリーという扱いはしない。
- CPUの機種、電源状態、ほかのプロセスによる負荷は未記録。記録した更新サンプルはいずれもP Core上だった。
- ソースのハッシュが作業前後で一致することを確認した。本体・依存・ビルド設定ファイルは編集していない。
- Wasm・ブラウザーのプロファイル取得や、改善案の実装は行っていない。
