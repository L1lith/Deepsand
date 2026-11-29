---
title: サンドボックスの仕組み
description: Deepsand が強制するもの、ユーザーが決定するもの、サンドボックスが到達できないもの。
---

# サンドボックスの仕組み

簡単に言うと、アシスタントは、ユーザーが選択したプロジェクトとユーザーが承認したフォルダー内で作業でき、コンピューター上の他の場所では作業できません。

Deepsand の約束は限定的でテスト可能です。サンドボックスはプロジェクト ディレクトリと明示的に許可したディレクトリに到達できますが、それ以外には到達できません。

## 境界線

コンテナーには、Deepsand が選択したバインド マウント以外のホスト ファイルシステムのビューがありません。コンテナのマウント名前空間内には他のホスト パスが存在しないため、エスケープ先のホスト ファイルがありません。

ここで説明するその他のすべては、その境界の上での多層防御です。

## 強制される内容

- ワークスペースと明示的な許可のみがホストからマウントされます。
- 応答スプールと状態ディレクトリは読み取り専用でマウントされます。
- コンテナー ランタイム ソケットは名前によって拒否されます。
- 
- 
- 

## ネットワークモード

|モード |何ができるのか |
| --- | --- |
|なし | Only the model endpoint through the Deepsand proxy. |
|許可リストに登録済み | The model endpoint, the proxy, and the hosts or addresses on the allowlist. |
|インターネット | Internet access, with local and private ranges blocked inside the container. |
|フル |ローカルネットワークブロックのないインターネットアクセス。 Use it only when the sandbox genuinely needs your local network. |



## 

アシスタントが HTML プレビューまたは画像を表示する場合、コンテンツはウィンドウに表示される前にホスト上で検証されます。 The HTML is sanitised, scripts and links are removed, and it is rendered in an iframe with an empty `sandbox` attribute and its own `default-src 'none'` policy. JavaScript は実行されず、プレビューはネットワーク リソースを読み込んだり、ホスト ファイルを読み込んだりできません。

An image must resolve inside `/workspace` or a grant, be a recognised PNG, JPEG, GIF or WebP file, and be passed to the window as data rather than a host path.カルーセルはすべてのスライドに同じ検証を適用し、合計サイズ制限があります。

プレビューに応答するボタンとテキスト フィールドは、iframe の外側のネイティブ ホスト コントロールです。 The assistant cannot supply a callback or a URL.プレビューの回答はモデルのデータであり、決してアクセス許可の付与ではありません。マウントを追加したり、ホストを許可したり、シークレットを公開したりすることはできません。 Closing and blocking are interface decisions;ブロックすると、プロジェクトの表示機能がオフになります。

## あなたが決めること

Deepsand never grants access automatically.リクエストは、要求しているパス、ホスト、ツール、またはリソースとともに届きます。サンドボックスは、ユーザーが決定するまで一時停止したままになります。

サンドボックスがすでに持っているものに対するリクエストは、説明付きで拒否されます。これは、自動許可は決して与えていない同意であるためです。 Anything ambiguous reaches you.

## 

- モデルプロバイダーは、送信されたコンテンツを確認できます。
- ワークスペースに配置したファイルはサンドボックスに表示され、変更または削除される可能性があります。
- 不正な形式のツールまたはモデル命令がアクセスを要求する可能性があります。 The decision remains yours.
- Docker itself is outside the boundary. Docker Desktop とホスト オペレーティング システムを最新の状態に保ちます。

## 続きを読む

各プロパティをアサートするテストを含む完全なセキュリティ モデルは [](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md) にあります。
