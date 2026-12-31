# RustネイティブのCPUカウンター調査

この文書は、update内での添字共有を導入する前の実装の調査記録。
現在の更新方式は [仕様](spec.md)、採用判断は [比較実験](experiments/native-index-sharing.md) を参照する。

## 結論

現在の `rem_euclid` 版をInstrumentsの **CPU Counters** で実行し、
命令処理の内訳、分岐予測ミス、L1データキャッシュ・TLBミスを取得した。
本体のソース・依存・ビルド設定は変更していない。

**この128×128の条件では、キャッシュミスや分岐予測ミスを主因とする根拠は弱い。**
次は、近傍計算で実行する命令量と、その依存関係を調べるのが有望。
ただし「演算が何%、メモリアクセスが何%」という排他的な時間配分までは測れていない。
特に、キャッシュにヒットするロードの費用や、整数除算の寄与は未分離。

| 観点 | 実測と判断 |
| --- | --- |
| 命令量・演算 | `Useful` が約75.7%。実行する処理自体を減らす方向が有望。ただし演算命令だけの割合ではない。 |
| 分岐 | 命令供給の不足は約1%、`Discarded` は非常に小さい。予測ミス自体は約140万回あり、分岐が無料という意味ではない。 |
| メモリ | L1Dロードミスは約7.5万〜9.6万回／約43億サイクル。キャッシュミス待ちが支配的とは考えにくいが、ヒット時のロードやアドレス計算の負担は残る。 |

[Time Profilerの調査](native-profile.md) では近傍計算が更新サンプルの約86%だった。
今回のカウンターは、その経路でキャッシュミス・予測ミス対策を優先するべきか判断する材料とする。
関数別サンプルの割合と、以下の命令帯域の割合は別の指標であり、掛け算して処理時間を算出しない。

## 条件

| 項目 | 条件 |
| --- | --- |
| 取得日 | 2026-12-31（ローカル日時） |
| CPU | Apple M1 Pro、P Core×8・E Core×2、メモリ32GB |
| OS / ツール | macOS 27.3.1（26C91）、Instruments 27.2（27B52） |
| Rust | rustc 1.101.0 / LLVM 23.1.8、aarch64-apple-darwin |
| 実行ファイル | 前回のTime Profiler用リリースビルドを再利用。デバッグ情報とフレームポインターあり |
| 対象 | `board::tests::update_many_benchmark`、128×128、グライダー |
| 更新 | ウォームアップ100世代、その後10,000世代を壁時計で計測 |
| カウンター | Guidedモード、EL0（ユーザー空間）、高頻度オプション無効 |
| 実行回数 | CPU Bottlenecks×2、L1Dミス×2、分岐予測ミス×2、命令供給の詳細×1 |

各回は別プロセスで実行した。カウンターの集計対象は、テスト名を持つワーカースレッド。
テストランナーのメインスレッドは除外した。
本体に計測区間のマーカーを追加していないため、初期化、ウォームアップ100世代、
計測する10,000世代、後処理を含む。壁時計の `totalMs` と範囲は一致しない。
大半のサイクルはP Core上だが、開始・終了付近にはE Core上の区間もあり、固定していない。

対象ソースのSHA-256が、前回ビルド時・今回の開始時・終了時で一致することを確認した。
ハッシュと各回の詳細は [native-counters-summary.json](profiles/native-counters-summary.json) に保存する。

## 命令処理の内訳

InstrumentsのCPU Bottlenecksモードによる、持続可能な命令帯域に対する内訳。
**関数の実行時間やCPU使用率の割合ではない。**
各区間の比率をサイクル数で加重平均した。
指標の意味は [AppleのCPUボトルネックの説明](https://developer.apple.com/documentation/xcode/addressing-cpu-bottlenecks) と、エクスポート内の指標説明に基づく。

| 指標 | 1回目 | 2回目 |
| --- | ---: | ---: |
| Cycles | 4,293,122,630 | 4,289,169,275 |
| Useful | 75.6955% | 75.7653% |
| Instruction Processing Bottleneck | 23.2820% | 23.2606% |
| Instruction Delivery Bottleneck | 1.0223% | 0.9740% |
| Discarded Bottleneck | 0.000162% | 0.000109% |
| テスト出力 `totalMs` | 1353.307666 | 1349.476000 |

- `Useful`：正しい経路で完了し、処理の進行に寄与した命令の帯域。演算・ロード・分岐などを含む。
- `Processing`：命令処理が追いつかず失われた帯域。演算の依存関係やメモリ待ちなどを含み、約23%を「演算時間」とは解釈できない。
- `Delivery`：命令の読み出し・デコード・供給が追いつかず失われた帯域。
- `Discarded`：誤予測などによる投機実行の破棄と回復に関する帯域。

命令供給の詳細モードでは、帯域不足0.7511%、供給遅延0.0732%だった。
別実行の値なので、上表との厳密な一致は要求しない。
供給側の値が小さく、正常に完了する命令の割合が高いことから、
命令列を短くする改善を先に調べる。ただし、この結果だけで整数除算を主因と断定しない。

## 分岐予測・メモリ依存のミス

`discarded_sampling` モードのカウンター値。下位分類は合計に含まれるため足し合わせない。

| 指標 | 1回目 | 2回目 |
| --- | ---: | ---: |
| Cycles | 4,296,630,225 | 4,276,572,118 |
| Incorrectly-predicted Branches | 1,397,245 | 1,398,201 |
| うちConditional Branches | 1,396,204 | 1,397,092 |
| うちOther Branches | 1,041 | 1,109 |
| Unpredicted Memory Dependencies | 3 | 5 |
| テスト出力 `totalMs` | 1350.019250 | 1351.676334 |

予測ミスは約0.325〜0.327回／1,000サイクルで、ほぼ条件分岐だった。
総分岐数は取得していないため、予測ミス率（ミス数÷分岐数）は算出しない。
この回数を固定のペナルティーで掛けて、遅延時間には変換しない。

CPU Bottlenecksの `Discarded` がほぼゼロでも、予測ミスがゼロという結果ではない。
両者は異なる実行・異なる指標で、帯域モデルの値とイベント数を直接対応づけられない。
この数値差の詳細な検証はしていないため、小さい `Discarded` だけから影響を厳密にゼロとは扱わない。
予測ミスが主因という積極的な根拠は得られていない、という判断にとどめる。
予測が当たる分岐にも命令の実行や供給の費用はあり、ループを減らす改善まで否定する結果ではない。

## データキャッシュ・TLB

`l1d_miss_sampling` モードのカウンター値。

| 指標 | 1回目 | 2回目 |
| --- | ---: | ---: |
| Cycles | 4,276,182,787 | 4,300,955,608 |
| L1D Cache Load Misses | 96,088 | 75,492 |
| L1D Cache Store Misses | 90,313 | 74,970 |
| L1D TLB Misses | 7,420 | 6,025 |
| テスト出力 `totalMs` | 1347.451458 | 1349.296250 |

L1Dロードミスは約0.018〜0.022回／1,000サイクル。
回数には揺れがあるが、実行時間はほぼ同じだった。
各バッファーは16KiB、2枚で32KiBであり、大きな盤面の結果に一般化しない。

この条件で大量のキャッシュミスが時間を支配するという仮説は支持されにくい。
ただし、総ロード・ストア数、L2以降のミス、メモリ帯域、ロード待ちのサイクル数は未取得。
したがって、上記をキャッシュミス率やDRAMアクセス数とは呼ばない。
ロードの発行能力、ヒット時のレイテンシー、アドレス計算への依存は、この測定では除外できない。

## 次の調査候補

1. 近傍ループについて、生成命令の数と依存関係を確認する。座標・添字の重複計算、ループ制御、ロード前のアドレス計算を対象にする。
2. 改善を試す場合は一時コピーで1項目ずつ比較し、速度・正しさ・カウンターの変化を確認する。
3. ネイティブで有望でもWasmでは再測定する。今回の結果をWasmのCPU挙動とみなさない。

これらは提案であり、本体の変更は行っていない。
以前の条件分岐による剰余回避は既に不採用であり、今回の結果を再採用の根拠にはしない。

後続の [近傍計算の改善比較](experiments/native-neighbors.md) では、一時コピーで生成コードと速度を比較した。
その実験でも本体への取り込みは行っていない。

## 再現・保存

ビルド方法は [前回の調査](native-profile.md) と同じ。
テスト実行ファイルを `<test-binary>` として、基本の取得は次の形。

```sh
xcrun xctrace record --template 'CPU Counters' \
  --output <artifact-dir>/bottlenecks-1.trace --time-limit 10s \
  --target-stdout <artifact-dir>/bottlenecks-1-stdout.txt \
  --launch -- <test-binary> update_many_benchmark --ignored --nocapture --test-threads=1

xcrun xctrace export --input <artifact-dir>/bottlenecks-1.trace \
  --xpath '/trace-toc/run[@number="1"]/data/table[@schema="MetricTable"]' \
  --output <artifact-dir>/bottlenecks-1-metrics.xml
```

詳細モードは `--show-recording-options` で取得した**完全なJSON**の
`CPU Counters.selectedCountingMode.countingMode` を、
`delivery`、`discarded_sampling`、`l1d_miss_sampling` に変更し、
`--recording-options <options.json>` で指定した。その他は既定値。
一部の項目だけのJSONでは、今回のツールは読み込みエラーになった。

`MetricTable` のXMLの `id` / `ref` を解決し、スレッド・時点・区間長・コア単位で集計した。
回数は合計、比率は `Σ(比率×Cycles) / ΣCycles`。
スタックサンプルの件数からミス回数を推定したものではない。

GitにはこのMarkdownと集計JSONを保存する。
XML（gzip）、集計スクリプト、テスト出力、取得オプション、ソースハッシュはプロジェクト外に保管した。

```text
/Users/novo/Documents/aptanastudio3workspace/rust-game-of-life-study-artifacts/native-cpu-counters-2026-12-31/
```

同じ環境では次で集計値を再生成できる（JSONの環境情報は別途追記している）。

```sh
COUNTER_ARTIFACT_DIR=/Users/novo/Documents/aptanastudio3workspace/rust-game-of-life-study-artifacts/native-cpu-counters-2026-12-31
python3 "$COUNTER_ARTIFACT_DIR/summarize-counters.py" "$COUNTER_ARTIFACT_DIR"
```

元の `.trace` と実行ファイルの参照は取得時の一時ディレクトリ
`/tmp/life-native-counters-1njxna4x/` にある。
調査専用ビルド・プロファイラー下での数値なので、通常の [速度の基準値](benchmark.md) は置き換えない。
7回すべて任意計測テストに成功した。Wasm・ブラウザーの実行やプロファイルは行っていない。
