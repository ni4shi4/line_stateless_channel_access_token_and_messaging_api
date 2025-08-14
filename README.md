# LINEステートレスチャネルアクセストークン + LINE Messaging API のサンプル

## 必要なツール

- [direnv](https://direnv.net/)

## 準備

- .envrc を作成
```bash
cp .envrc.example .envrc
```
- .envrc を編集

| 環境変数名 | 説明 | 取得方法 |
| --- | --- | --- |
| LINE_CHANNEL_ID | チャネルID | Line Developersコンソール |
| LINE_KID | アサーション署名キーに紐づくID (`kid`) | Line Developersコンソール |
| LINE_PRIVATE_JWK_PATH | アサーション署名キーの秘密鍵への絶対パス | - |
| LINE_USER_ID | メッセージを送信するユーザーのID | Line Developersコンソール |

- .envrc を読み込む
```bash
direnv allow
```

## 実行
```bash
cargo run
```

## 参照

- https://developers.line.biz/ja/docs/messaging-api/generate-json-web-token/
