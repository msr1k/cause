# cause の開発計画

外部依存ゼロのまま、Rust で型付きエラーを手軽に扱えるようにする。
呼び出し側は enum で処理を分岐し、調査時にはメッセージ、発生位置、元のエラーを確認できるようにする。

0.1.2 では、利用者がエラーを変換するたびに `map_err` で分類と原因を結び付ける必要がある。
この手間を減らす `ResultExt` を機能追加の最優先とする。先に原因の表示と型制約を整える。
以下のバージョンと API 名は提案段階にある。

## 0.1.3 既存の挙動をテストで確認する

- [ ] [README](README.md) と [クレートのドキュメント](src/lib.rs) で、`NotFoundError` の出力例を修正する。変更履歴の `Cuase` も修正する。
- [ ] [マクロのテスト](tests/macro_test.rs) で、固定したパスと行番号を `file!()` と `line!()` から求める。テストの上に空行を追加しても成功することを確認する。
- [ ] [単体テスト](src/lib.rs) の表示確認を `println!` からアサーションに替える。メッセージの有無と、`source()` から元の `std::io::Error` を取得できることを検証する。
- [ ] `message()` の実装を `self.msg.as_ref()` に簡略化する。戻り値の型は維持する。

## 0.2.0 エラーの表示と相互運用性を改善する

### 原因の重複表示を防ぐ

0.1.2 で `Load → Read → disk` の順にエラーを重ね、`source()` をたどって各層を表示すると、`disk` が3回出力される。

- [ ] [Rust の表示指針](https://doc.rust-lang.org/std/error/trait.Error.html) に合わせ、`{}` では自身の分類とメッセージだけを出力する。原因は `source()` で返す。
- [ ] `{:#}` で原因を順に表示する。各層の通常表示を使い、上記の例で各エラーが1回ずつ出ることをテストする。
- [ ] `Display` では中間の `String` を組み立てず、`write!` でフォーマッターに直接書き込む。

### 分類、メッセージ、発生位置を分ける

- [ ] `kind() -> &T` を追加する。`match err.kind()` で分類できる例を掲載し、既存の `cause()` と `Deref` の扱いを決める。
- [ ] `message()` を `Option<&str>` に変更し、`as_deref()` で返す。
- [ ] `#[track_caller]` と `std::panic::Location` で呼び出し位置を記録し、`location()` から取得できるようにする。
- [ ] `cause!(kind, "oops")` と `cause!(kind).msg("oops")` の両方で、メッセージが `"oops"` になり、発生位置が残ることを debug と release で検証する。
- [ ] `.msg()` と `.src()` に対し、`.with_message()` と `.with_source()` を採用するか決める。

### 他のエラー型と組み合わせる

- [ ] 原因の格納型と `src()` の引数に `Sync` を追加する。`Cause<()>` が `Send + Sync` を満たすことをコンパイル時に検証する。
- [ ] 移行ガイドに、`Sync` を満たさない原因の扱い、表示形式、`message()` の戻り値、発生位置の取得方法の変更を書く。

## 0.3.0 エラー変換の記述を減らす

次のコードを利用例としてコンパイルできることを目標にする。

```rust
use cause::{Cause, ResultExt};

#[derive(Debug)]
enum Kind {
    Read,
    Parse,
}

fn load(path: &str) -> Result<u32, Cause<Kind>> {
    let text = std::fs::read_to_string(path)
        .with_cause(Kind::Read, || format!("Failed to read {path}"))?;

    text.trim().parse().cause(Kind::Parse)
}
```

- [ ] `ResultExt::cause(kind)` で成功値をそのまま返し、失敗時は元のエラーを `source()` に保持する。
- [ ] `ResultExt::with_cause(kind, f)` で失敗時だけ `f` を呼ぶ。発生位置が利用者の呼び出し行になることも確認する。
- [ ] `Cause::map_kind()` で分類の型を変換できるようにする。メッセージ、原因、発生位置が変わらないことを検証する。
- [ ] README の冒頭に「Typed errors without boilerplate.」と上の例を掲載する。`anyhow`、`thiserror`、`cause` がそれぞれ適する場面を説明する。

## 0.4.0 実用例とメモリ使用量を見直す

- [ ] 設定ファイルの読み込み例と、データ層のエラーをサービス層の分類に変換する例を追加する。元の分類を残す `.cause()` と置き換える `.map_kind()` を使い分ける。
- [ ] `Cow<'static, str>` で固定文字列のヒープ確保を省く案を評価する。短い寿命の `&str` を渡す既存コードへの影響も確認して採否を決める。

## 1.0.0 公開 API を安定させる

- [ ] 最低サポート Rust バージョン、互換性方針、非推奨 API の移行方法を明記する。
- [ ] `cargo test` と `cargo test --release` を CI で実行し、利用例を含めて両方で成功させる。

## 将来の検討事項と対象外の機能

- [ ] 組み込み用途の需要を確認し、`no_std + alloc` 対応の採否を決める。

独自の derive マクロ、HTTP や特定フレームワークとの連携、ログ出力、高度な診断レポートは当面の対象外とする。
エラーの分類と原因の保持に機能を絞り、外部依存ゼロを維持する。
