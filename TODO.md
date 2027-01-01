# cause の開発計画

外部依存ゼロのまま、Rust で型付きエラーを手軽に扱えるようにする。
呼び出し側は `kind()` で処理を分岐し、調査時にはコンテキスト、発生位置、元のエラーを確認できるようにする。

## 設計方針

エラーの説明は分類型 `K` の `Display` に委ねる。`Cause<K>` は発生時の状況をコンテキストとして付け加える。
例えば、設定ファイルの読み込みに失敗したとき、同じコンテキストでも分類型の定義によって表示が変わる。

| 分類型の定義 | コンテキストなし | コンテキストあり |
|---|---|---|
| `cause::display_from_debug!(Kind);` | `Config` | `Config: Failed to read config.toml` |
| `thiserror` の `#[error("Configuration error")]` | `Configuration error` | `Configuration error: Failed to read config.toml` |

利用者は手書きの `Display` も選べる。`cause` 本体は `thiserror` に依存せず、独自のメッセージ定義構文も提供しない。
未リリースのバージョンと API 名は暫定とする。

## 0.2.0 エラーの表示と相互運用性を改善し、エラー変換の記述を減らす

### 既存の挙動をテストで確認する

- [x] [README](README.md) と [クレートのドキュメント](src/lib.rs) で、`NotFoundError` の出力例を修正する。変更履歴の `Cuase` も修正する。
- [x] [マクロのテスト](tests/macro_test.rs) で、固定したパスと行番号を `file!()` と `line!()` から求める。テストの上に空行を追加しても成功することを確認する。
- [x] [単体テスト](src/lib.rs) の表示確認を `println!` からアサーションに替える。メッセージの有無と、`source()` から元の `std::io::Error` を取得できることを検証する。
- [x] `message()` の実装を `self.msg.as_ref()` に簡略化する。戻り値の型は維持する。

### 分類型の表示を選べるようにする

- [x] `Cause<K>` の `Display` を `K: Display`、`Error` を `K: Debug + Display` の条件で実装する。生成や `kind()` の呼び出しには表示用の制約を課さない。
- [x] `macro_rules!` で `display_from_debug!` を提供する。利用者が定義した型に、`Debug` 表現をそのまま出力する `Display` を実装する。
- [x] 上表の両方の表示を確認する。`thiserror` の併用例は利用側のクレートで検証する。既に `Display` を実装した型に補助マクロを使うと実装が重複することを明記する。

### 原因の重複表示を防ぐ

0.1.2 で `Load → Read → disk` の順にエラーを重ね、`source()` をたどって各層を表示すると、`disk` が3回出力される。

- [x] [Rust の表示指針](https://doc.rust-lang.org/std/error/trait.Error.html) に合わせ、`{}` では分類の説明を出力し、コンテキストがあるときだけ `: ` と本文を続ける。原因は `source()` で返す。
- [x] `{:#}` で原因を順に表示する。各層の通常表示を使い、上記の例で各エラーが1回ずつ出ることをテストする。
- [x] `Display` では中間の `String` を組み立てず、`write!` でフォーマッターに直接書き込む。

### 分類、コンテキスト、原因、発生位置を分ける

- [x] 分類の取得を `kind()` に統一し、既存の `cause()` と `Deref` を削除した。
- [x] `.msg()` を `.with_context()` に、`message()` を `context() -> Option<&str>` に移行する。分類の説明は `context()` に含めない。
- [x] `.src()` を `.with_source()` に移行する。元のエラーは引き続き `Error::source()` から取得できるようにする。
- [x] `#[track_caller]` と `std::panic::Location` で呼び出し位置を記録し、`location()` から取得できるようにする。
- [x] `cause!(kind, "oops")` と `Cause::new(kind).with_context("oops")` の両方で、`context()` が `Some("oops")` を返し、発生位置が残ることを debug と release で検証する。
- [x] `cause!` を非推奨にし、警告と移行ガイドに `Cause::new(kind)` と `Cause::new(kind).with_context(text)` を示す。

### 他のエラー型と組み合わせる

- [x] 原因の格納型と `with_source()` の引数に `Sync` を追加する。上表の `Cause<Kind>` が `Error + Send + Sync` を満たすことをコンパイル時に検証する。
- [x] 移行ガイドに、従来 `Debug` だけを実装していた自作の分類型に補助マクロを追加する例を載せる。メソッド名、戻り値、表示形式、発生位置の変更と、`Sync` を満たさない原因の扱いも説明する。

### エラー変換の記述を減らす

[README](README.md) の利用例では、読み込みと解析の失敗を別々に分類する。

```rust
use cause::{Cause, ResultExt};

#[derive(Debug)]
enum Kind {
    Read,
    Parse,
}

cause::display_from_debug!(Kind);

fn load(path: &str) -> Result<u32, Cause<Kind>> {
    let text = std::fs::read_to_string(path)
        .with_cause(Kind::Read, || format!("Failed to read {path}"))?;

    text.trim().parse().cause(Kind::Parse)
}
```

- [x] `ResultExt::cause(kind)` で成功値をそのまま返し、失敗時は元のエラーを `source()` に保持する。
- [x] `ResultExt::with_cause(kind, f)` で失敗時だけ `f` を呼び、戻り値をコンテキストに設定する。発生位置が利用者の呼び出し行になることも確認する。
- [x] `Cause::map_kind()` で分類の型を変換できるようにする。表示が変換先の `Display` に従い、コンテキスト、原因、発生位置が変わらないことを検証する。
- [x] README の冒頭に上の例を掲載する。補助マクロを `thiserror` の derive に置き換えても `load` の本体は変わらないことを示す。`anyhow` が適する場面も説明する。

## 0.3.0 非推奨のマクロを削除する

- [x] 非推奨の `cause!` とその互換性テストを削除する。

## 0.4.0 実用例とメモリ使用量を見直す

- [x] [設定ファイルの読み込み例](examples/config.rs)と、[データ層のエラーをサービス層の分類に変換する例](examples/service.rs)を追加する。元の分類を残す `.cause()` と置き換える `.map_kind()` を使い分ける。
- [x] `Cow<'static, str>` の採用を見送り、`Option<String>` と `Into<String>` を維持する。
  `Into<Cow<'static, str>>` に変更すると、文字列リテラルのヒープ確保を省ける。
  一方、ローカル変数から借りた `&str` を渡す `.with_context(path.as_str())` と `.with_cause(kind, || path.as_str())` はどちらもコンパイルエラー（E0597）になった。

## 1.0.0 公開 API を安定させる

- [ ] 最低サポート Rust バージョン、互換性方針、非推奨 API の移行方法を明記する。
- [ ] `cargo test` と `cargo test --release` を CI で実行し、利用例を含めて両方で成功させる。

## 将来の検討事項と対象外の機能

- [ ] 組み込み用途の需要を確認し、`no_std + alloc` 対応の採否を決める。

独自の derive マクロ、HTTP や特定フレームワークとの連携、ログ出力、高度な診断レポートは当面の対象外とする。
エラーの分類と原因の保持に機能を絞り、外部依存ゼロを維持する。
