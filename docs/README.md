# ドキュメント

- [現在の仕様](spec.md)：盤面、更新ルール、公開APIと内部構造。
- [計測方法と基準値](benchmark.md)：採用実装の計測条件・参考値とビルド方法。
- [Rayonによる行単位の並列化の比較と採用判断](experiments/native-rayon.md)：`parallel` featureでネイティブの逐次・並列を切り替え、Wasmは逐次処理を維持。比較結果とテスト手順。
- [2段階畳み込みのWasm生成コード調査](wasm-convolution-analysis.md)：通常設定のSIMD不在と追加走査を確認。SIMD診断版・Node比較、ブラウザーの減速原因の未確定範囲。
- [2段階畳み込み導入前のRustネイティブの実行時プロファイル](native-profile-row-slices.md)：8近傍を直接加算する行スライス版の分布を、生のPCと生成コードで照合。
- [横・縦2段階の畳み込み比較と採用判断](experiments/native-convolution.md)：中間バッファーで合計を分解し、縦方向の複数セルSIMD化・速度・追加メモリを確認して本体へ採用。
- [自動ベクトル化を無効にした比較](experiments/native-no-vector.md)：同一ソースを別フラグでビルドし、スカラー加算への変化と速度を確認。未採用。
- [一時コピーでのu32加算の比較](experiments/native-u32-sum.md)：加算型を広げてもSIMD加算・取り出しが残った実験。未採用。
- [行スライス導入前のRustネイティブの実行時プロファイル](native-profile-shared.md)：添字共有版を再計測し、PCと生成コードで重い領域を照合。
- [行スライス化の比較と採用判断](experiments/native-row-slices.md)：行の長さを明示した際の境界確認とネイティブ速度の変化。比較後に本体へ採用。
- [変更前のRustネイティブの実行時プロファイル](native-profile.md)：Time Profilerで取得した負荷の分布、重い箇所、集計データ。
- [変更前のRustネイティブのCPUカウンター](native-cpu-counters.md)：命令帯域の内訳、分岐予測ミス、L1データキャッシュ・TLBミス。
- [一時コピーでの近傍計算の改善比較](experiments/native-neighbors.md)：ループ展開・座標計算の共有・インライン化のネイティブ比較。未採用。
- [添字共有・事前計算の比較と採用判断](experiments/native-index-sharing.md)：速度・追加メモリ・生成時の費用を比較し、可読性も考慮してupdate内の共有を採用。
- [不採用実験：条件分岐による剰余回避](experiments/conditional-index.md)：失敗したチューニングの仮説・計測結果・復元判断。
- [不採用実験の生成コード調査](codegen-analysis.md)：条件分岐追加による性能低下と切り分け実験。

合意済みの仕様と現時点の実装を記録する。提案や未決定事項は、その旨を明記する。

調査用のソースコピー・計測スクリプト・生ログは、プロジェクト内の [artifacts/](../artifacts/) に保管する。
`artifacts/` は `.gitignore` で除外し、調査結果のMarkdownと集計JSONは引き続きGitに残す。
集計JSONの `artifact_directory` はプロジェクトルートからの相対パス。成果物自体はcloneに含まれない。
