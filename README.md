# そろばんのもり

幼児が、珠を動かしながら数と計算に親しむための静的サイトです。アプリケーションの描画・イベント処理・出題・採点・お手本は **Rust** で実装し、WebAssembly で実行します。JavaScript は wasm-bindgen が生成するブラウザー連携コードと初期化だけです。サーバー、データベース、JavaScript フレームワークは不要です。

## できること

- 日本式の3桁そろばん（上1珠・下4珠）。珠のタップ、上下スワイプ、キーボード操作。
- 四則演算の自動出題、2段階の難易度、問題の手入力。
- 珠の位置から数を読み取って採点。正解すると「きょうの できた！」が増えます（ページ内のみ。再読込でリセット）。
- 指の SVG イラストと珠のアニメーションで、通常5秒／ゆっくり8秒ごとに1手を表示。一時停止・1手ずつ進む・自分で練習に戻る操作。
- 5珠の交換、繰り上がり・繰り下がりの説明。掛け算は足し算の繰り返し、割り算は引き算の繰り返しで意味を説明します。伝統的な乗除算の運珠法を教えるものではありません。
- ひらがな中心の画面、スマートフォン対応、キーボード・読み上げ用ラベル、動きを減らす設定への対応。

自動出題：入門の加減算は0〜10、挑戦は0〜99。乗除算は入門1〜5、挑戦1〜9の組合せ。割り算は割り切れる整数のみです。手入力の被演算数と答えは0〜999、負数・小数・余り・ゼロ除算には対応しません。大きな掛け算・割り算を手入力すると、繰り返しのお手本は長くなります。

お手本では珠を交換する途中に一時的な数が表示されます。手順の説明に示した「うごかしおわると」の値で確かめてください。答え合わせはお手本中にはできません。

## ローカルで起動

必要：Node.js 22以降、npm、curl、Rust のビルドに必要な C コンパイラー・リンカーと OpenSSL 開発ライブラリ。Rust は `rust-toolchain.toml` で1.85.1に固定しています。

```sh
npm ci
npm run dev
```

初回のビルドで Rust がなければ `scripts/build.sh` が作業ディレクトリ内へ導入します。wasm-bindgen-cli 0.2.100 も初回に導入します。初回は数分かかります。`http://localhost:3000` を開きます。

```sh
npm run build     # dist/ に静的ファイルを生成
cargo test --locked
npx playwright install chromium
npm run test:e2e  # ビルド後にブラウザーで操作・表示を検証
cargo fmt --all -- --check
cargo clippy --locked --target wasm32-unknown-unknown -- -D warnings
```

Rust を自動導入した場合は、同じシェルで `PATH="$PWD/.build-tools/cargo/bin:$PATH" CARGO_HOME="$PWD/.build-tools/cargo" RUSTUP_HOME="$PWD/.build-tools/rustup"` を export してから cargo コマンドを実行してください。

## Cloudflare Workers に Wrangler で公開

`wrangler.jsonc` の Static Assets 設定で `dist/` を配信します。Worker サーバーコードは不要です。

```sh
npm ci
npx wrangler login
npm run deploy
```

CI の場合は `CLOUDFLARE_API_TOKEN`（Workers Scripts 編集権限）と `CLOUDFLARE_ACCOUNT_ID` を秘密の環境変数として設定します。トークンをリポジトリに保存しないでください。

### Cloudflare 側で GitHub からビルド

Cloudflare ダッシュボード → Workers & Pages → Create → Import a repository でこのリポジトリを選択します。

| 項目 | 値 |
|---|---|
| プロジェクト種別 | Workers（Static Assets） |
| プロジェクト名 | `soroban`（変更時は wrangler.jsonc も変更） |
| ルートディレクトリ | リポジトリルート |
| 本番ブランチ | `master` |
| ビルドコマンド | `npm run build` |
| デプロイコマンド | `npx wrangler deploy` |
| Node.js | 22以上（必要に応じて `NODE_VERSION=22`） |

Workers Builds が npm 依存をインストールし、ビルドスクリプトが Rust と wasm32 ターゲットを準備し、静的ファイルを作成します。ビルドとデプロイを分けているためデプロイコマンドは `npm run deploy` にしないでください（二重ビルドになります）。初回のビルドでは外部への Rust/Crates ダウンロードが必要です。

Cloudflare Pages を使用する場合も同じ `npm run build`、出力先 `dist` を指定できます。Pages 用に `wrangler.jsonc` は使用せず、CLI は `npx wrangler pages deploy dist --project-name soroban` を使用してください。

## 構成

- `src/lib.rs`：そろばんの数値・四則演算・出題・お手本とユニットテスト。
- `src/app.rs`：Rust の DOM 描画・操作・タイマー。
- `public/`：HTML シェル、CSS、指の SVG イラスト。
- `scripts/build.sh`：Cloudflare とローカル共通のビルド。
- `.github/workflows/ci.yml`：Rust 検証と WebAssembly のビルド。

Google Fonts に接続できない場合もシステムの日本語フォントで動作します。分析・追跡や個人情報の送信は行いません。

## スマートフォン・タブレットの操作

タッチ端末、または幅1100px以下では、縦長のそろばんと1列の画面に切り替わります。幅320pxでも、珠の判定領域と主要ボタンは44×44 CSS px以上です。珠の四辺・角まで透明な長方形で判定し、隣の珠の判定領域が重ならないようにしています。

珠から指が外れても Pointer Capture でドラッグを追跡します。指ごとの ID を確認し、2本目の指やキャンセルされた操作で珠を動かしません。そろばん上ではページのスクロールを止め、そろばんの外では通常どおりスクロールできます。画面のセーフエリアも確保しています。

「おしえて」は数式のすぐ下に配置しています。お手本を開くと説明までスクロールし、珠の近くで一時停止・1手ずつ進む・自分で練習に戻る操作ができます。スマートフォンでは見出しや補足を小さくまとめ、珠を大きくしています。

`npm run test:e2e` は通常操作に加え、Chromium のタッチ端末エミュレーションで320、390、430、768、820、1024、1180pxの画面、珠の端、ドラッグ、キャンセル、複数ポインター、画面回転を検証します。端末そのもののタッチセンサーや、OSの画面端ジェスチャーを再現するテストではありません。
