---
title: よくある質問
description: プロジェクト、権限、データ、更新に関する短い回答。
outline: false
aside: false
---

# よくある質問

カテゴリを選択して開きます。すべてのセクションを再度閉じることができます。

<div class="faq-topics">
<a class="faq-topic" href="#privacy-files-and-data">
<span class="faq-topic-number">01</span>
<span class="faq-topic-title">プライバシー、ファイル、データ</span>
<span class="faq-topic-copy">サンドボックスで表示できるもの、会話がどこに存在するか、付与によって何が変更されるか。</span>
</a>
<a class="faq-topic" href="#models-keys-and-secrets">
<span class="faq-topic-number">02</span>
<span class="faq-topic-title">モデル、キー、シークレット</span>
<span class="faq-topic-copy">モデルを選択し、支払いを減らし、労力を考え、モデル リクエストに資格情報を含めないようにします。</span>
</a>
<a class="faq-topic" href="#running-projects-and-docker">
<span class="faq-topic-number">03</span>
<span class="faq-topic-title">プロジェクトと Docker の実行</span>
<span class="faq-topic-copy">Docker の回復、オフライン使用、およびサンドボックスまたは Docker Desktop がスリープ状態になる理由。</span>
</a>
<a class="faq-topic" href="#previews-and-permissions">
<span class="faq-topic-number">04</span>
<span class="faq-topic-title">プレビューと権限</span>
<span class="faq-topic-copy">アシスタントのプレビュー、質問フォーム、サンドボックスを保持するリクエスト。</span>
</a>
<a class="faq-topic" href="#terminal-and-quitting">
<span class="faq-topic-number">05</span>
<span class="faq-topic-title">終了と終了</span>
<span class="faq-topic-copy">改行、コピーと中断、添付、および非表示のプロセスなしでの終了。</span>
</a>
<a class="faq-topic" href="#updates-tools-and-security">
<span class="faq-topic-number">06</span>
<span class="faq-topic-title">アップデート、ツール、セキュリティ</span>
<span class="faq-topic-copy">コマンド ラインを使用してアプリを更新し、責任を持ってセキュリティ問題を報告します。</span>
</a>
</div>

<details id="privacy-files-and-data" class="faq-category">
<summary><h2 class="faq-category-title">プライバシー、ファイル、データ</h2></summary>
<div class="faq-category-body">

### DeepCode は私のホーム ディレクトリを認識しますか?

いいえ。サンドボックスは、`/workspace` にあるプロジェクト ディレクトリと、明示的に付与したディレクトリを認識します。ホスト ファイルシステムの残りの部分はマウントされていません。

### ディレクトリ要求を承認するとどうなりますか?

Deepsand はディレクトリを許可として追加し、新しいマウントが接続されたコンテナを再作成し、DeepCode セッションを再開します。実行中のサンドボックスは、再作成されなければバインド マウントを取得できません。

### 私の会話はどこに保存されますか?

会話履歴、セッション、添付ファイル、生成されたスキルは、プロジェクトごとの Docker ボリュームに保存されます。ディスク上のプロジェクト フォルダーには、コードとファイルのみが含まれます。

Deepsand からプロジェクトを削除しても、そのボリュームは削除されません。プロジェクトの DeepCode データを消去すると、ボリュームは削除されますが、プロジェクト フォルダーはそのまま残ります。

</div>
</details>

<details id="models-keys-and-secrets" class="faq-category">
<summary><h2 class="faq-category-title">モデル、キー、シークレット</h2></summary>
<div class="faq-category-body">

### API キーとシークレットはどこに保存されますか?

シークレットは、オペレーティング システムのキーストアが保持するキーを使用して保存時に暗号化され、サンドボックスの起動時にのみ環境変数としてサンドボックスに挿入されます。インターフェイスには名前と長さが表示されますが、保存されている値は表示されません。

資格情報はホストの DeepCode 構成から継承することもできます。プロジェクトフォルダーにはコピーされません。

### シークレットはモデルに送信されますか?

既知のプロジェクト シークレットとモデル API キーは、モデル リクエスト本文内でサンドボックスから出力される前に `[SECRET REDACTED]` に置き換えられます。 Deepsand がコピーするテキスト ファイルも同じ方法で編集されます。これは、エージェントがトークンをエコーし​​たり、`.env` ファイルを添付したりする一般的な事故を捕捉しますが、保証はありません。変換された値や非常に短い値、バイナリ ファイルや圧縮ファイル、モデル クライアントを通過しないリクエストも引き続き通過できます。ワークスペース ファイルの内容は、モデル リクエストを入力するときに編集されます。ディスク上のファイルは変更されないため、ローカル ツールは引き続きそのファイルを使用できます。

### 各プロジェクトで異なるモデルを使用できますか?

はい。プロジェクトは、ホスト構成を継承したり、独自の設定でモデル、ベース URL、資格情報をオーバーライドしたりできます。ヘッダー セレクターはプロジェクトのモデルを選択することもできます。 **構成に従う** は、プロジェクトがピン留めしていないことを意味します。

### コストを抑えるにはどのモデルを使用すればよいですか?

ほとんどのタスクにはフラッシュ モデルを使用します。 Deepsand のデフォルトは `deepseek-v4-flash` で、日常のコーディング、説明、編集にはこれが安価な選択肢です。 `deepseek-v4-pro` は、フラッシュに明らかに問題がある場合や、プロ モデルの方が実行コストがかかるため、追加の機能が必要な作業用に予約してください。

プロジェクトヘッダーまたは DeepCode ターミナルの `/model` からモデルを切り替えます。 Deepsand を初めて試す場合は、フラッシュから始めて、それが必要なタスクがある場合にのみプロに移行してください。

### 思考スライダーは何をするのですか?

思考スライダーは、プロジェクト ヘッダーのモデル セレクターの隣にあります。モデルが応答する前にどれだけの推論を行うかを制御します。

|停止 |意味 |
| --- | --- |
| **オフ** |答える前に考えないでください。最速ですが、最も慎重ではありません。 |
| **素早い** |細かく指定された編集については、少し考えてみましょう。 |
| **バランスの取れた** |適度な思考。中間停止であり、実際の作業では賢明なデフォルトです。 |
| **深い** |モデルができる限り真剣に考えてください。最も遅く、最も高価です。 |
| **デフォルト** |ホスト `settings.json` に従います。何も表示されない場合、DeepCode はバランス状態に戻ります。 |

ほとんどのタスクでは、スライダーを **バランスの取れた** に維持します。これは中間の設定であり、すべてのリクエストで最も遅く、最も高価な推論に料金を支払うことなく、良好な結果が得られます。本当に難しい問題の場合のみ **深い** に移行し、小規模で予測可能な編集には **オフ** または **素早い** を使用してください。

### Deepsand は DeepSeek でのみ動作しますか?

いいえ。DeepSeek は Deepsand に付属するモデルおよびエンドポイントであるためデフォルトですが、Deepsand はモデル名、ベース URL、および API キーを使用して DeepCode CLI を構成します。 CLI が呼び出すことができる API を公開する別のプロバイダー (通常は OpenAI 互換エンドポイント) を指すことができます。

プロバイダーのベース URL とモデルを **設定** またはプロジェクト独自の資格情報に設定し、そのプロバイダーの API キーを同じ場所に保存します。サンドボックスのネットワーク ポリシーでは、プロバイダーのエンドポイントも許可する必要があります。

</div>
</details>

<details id="running-projects-and-docker" class="faq-category">
<summary><h2 class="faq-category-title">プロジェクトと Docker の実行</h2></summary>
<div class="faq-category-body">

### Docker Desktop が実行されていない場合、または応答を停止した場合はどうなりますか?

Deepsand は、Docker エンジンなしではサンドボックスを開始できません。 Docker Desktop が動作していない場合は、Docker Desktop を始動し、エンジンの始動が完了するまで待ちます。 Deepsand は、ウィンドウがフォーカスを取り戻したときに再チェックし、ステータス ストリップが再試行を提案します。

Docker Desktop はまだ実行中ですが、エンジンが応答を停止している場合があります。 Deepsand を再起動しても問題は解決しません。 Docker Desktop自体を再起動する必要があります。

- **アプリ内コントロールが表示されたらそれを使用します。** Deepsand が Docker Desktop を検出すると、ステータス ストリップまたは端末警告に **Docker Desktop を再起動します…** が表示されます。このコントロールは、Windows で使用する WSL プロセスを含む Docker エンジンを再起動し、コンテナーが再び起動できるようになるまで待機します。
- **Windows:** 通知領域の Docker クジラを右クリックし、[**再起動**] を選択します。そのオプションがない場合は、Docker Desktop を開き、**トラブルシューティング**、**Docker Desktopを再起動します** の順に選択します。
- **macOS:** メニュー バーの Docker クジラをクリックし、**再起動** を選択します。
- **Linux:** Docker Desktop メニューを開き、**トラブルシューティング**、**Docker Desktopを再起動します** の順に選択します。 Docker Desktop の代わりに Docker Engine を使用する場合は、そのサービス (`sudo systemctl restart docker` など) を再起動します。

Docker Desktop を再起動すると、Deepsand に関係のないコンテナを含む、マシン上のすべてのコンテナが終了します。 Deepsand は再起動を提案しますが、自動的には実行されません。プラットフォーム固有のメニューについては、[Docker のトラブルシューティング ドキュメント](https://docs.docker.com/desktop/troubleshoot-and-support/troubleshoot/) を参照してください。

### インターネットにアクセスせずに Deepsand を使用できますか?

モデルにはエンドポイントが必要です。 `none` ネットワーク モードでは、そのエンドポイントのみが Deepsand プロキシ経由で到達可能です。必要なホストを許可しない限り、パッケージのインストールやその他のネットワーク アクセスは失敗します。

### サンドボックスが一時停止したり、Docker Desktop がスリープ状態になったのはなぜですか?

静かな 5 分間の後、Deepsand は CPU を節約するためにサンドボックスを一時停止します。静かな 30 分間が経過し、すべてのサンドボックスがすでに一時停止されると、Docker Desktop を停止して VM のメモリを解放します。ポップアップの操作はアクティビティとしてカウントされるため、ポップアップを読んだり入力したりしてもアイドル タイマーはトリガーされません。プロジェクト リストには **アイドル状態** または **開催** が表示され、Docker ステータスには [スタート] ボタンのある **Docker 眠っています** が表示されます。次に実行すると自動的に起動します。

</div>
</details>

<details id="previews-and-permissions" class="faq-category">
<summary><h2 class="faq-category-title">プレビューと権限</h2></summary>
<div class="faq-category-body">

### HTMLプレビューや画像表示とは何ですか?

アシスタントは、端末内でのみ説明するのではなく、Deepsand ウィンドウに何か (静的ページのモックアップ、スクリーンショット、グラフ、画像のカルーセルなど) を表示できるようになります。画像表示はデフォルトでオンになっています。 HTML プレビューはデフォルトではオフになっています。 **ツール → エージェントインターフェイス** にはそれぞれ、**デフォルト**、**有効**、**無効** の 3 つの答えがあります。 **デフォルト** は、**設定 → 新しいプロジェクトのデフォルト** のカスタム グローバル デフォルトに従い、次に Deepsand の組み込みデフォルトに従い、プロジェクト独自の **有効** または **無効** の選択が優先されます。

HTML プレビューはホスト上でサニタイズされ、JavaScript は実行されず、コンピューターからリモート ページやファイルを読み込むことはできません。画像プレビューでは、プロジェクトまたは共有フォルダーから PNG、JPEG、GIF、および WebP を受け入れます。カルーセルには最大 12 個の画像を保持でき、矢印、ドット、または矢印キーを使用して参照できます。

アシスタントはボタンやテキスト フィールドを追加でき、どちらの種類のプレビューでも短い質問フォーム (オプションの 1 つのコメント、または一緒に送信された一連の質問) を含めることができます。これらはオプションであり、そのラベルはアシスタント独自の表現です。プレビューの回答はアクセス許可ではありません。フォルダー、ネットワークの宛先、またはシークレットを許可することはありません。 **…** メニューを使用して、プロジェクトの表示機能をブロックします。ブロックは、ツールで再度オンにするまで最終的なものになります。完全なフローについては、[デスクトップの機能](./desktop) を参照してください。

### HTML プレビュー内のボタンが何もしないのはなぜですか?

これらは静的ページの一部であり、ライブ コントロールではありません。 JavaScript は意図的に無効になっているため、エージェントは Deepsand の特権ウィンドウでコードを実行できません。アシスタントが選択肢を必要とする場合は、ホストがレンダリングしたボタン、テキスト フィールド、または質問フォームをプレビューの下に追加する必要があります。これらは応答を送信するコントロールです。

### Deepsand が閉じると、開いているプレビューまたは許可リクエストはどうなりますか?

Deepsand がそれをキャッシュします。次回の実行では、最後の会話が再開され、**以前のセッションから復元** メモを含むポップアップが再度開きます。それに答えると、その決定が再開された会話にフィードバックされるため、プロセスが停止しても作業が失われることはありません。

</div>
</details>

<details id="terminal-and-quitting" class="faq-category">
<summary><h2 class="faq-category-title">終了と終了</h2></summary>
<div class="faq-category-body">

### プロンプトに改行を追加するにはどうすればよいですか?

中断したい位置で `Shift+Enter` または `Ctrl+J` を押します。 `Enter` のみがプロンプトを送信します。貼り付けられた複数行のテキストは、一度に 1 行ずつ送信されるのではなく、改行がそのままの状態で挿入されます。

### Ctrl+C は今何をしますか?

端子の選択をコピーします。選択しないと何も行わず、中断されることもありません。実行中のターンまたはコマンドを中断するには、`Ctrl+T` を使用します。 `Esc` も現行モデルのターンを中断します。 `Ctrl+Shift+C` もコピー ショートカットです。

ターンを中断すると、そのターンが待機していた許可リクエストやプレビューも取り消されるため、ポップアップはそれを要求した会話より長く存続しません。

### スクリーンショットやファイルを添付するにはどうすればよいですか?

1 つ以上のファイルを端末にドラッグするか、スクリーンショットまたは `Ctrl+V` を含むファイルを貼り付けます。 Deepsand は、サンドボックスのパスをテキストとしてプロンプトに挿入します。内容を確認し、`Enter` を押して送信します。プロジェクト内のファイルまたは許可されたフォルダーは、サンドボックスがすでに認識している場所で参照されます。他の場所からのファイルは、確認後に一時的な受信フォルダーにコピーされます。**二度と警告しないでください** の選択は **設定→動作** にあります。

### Deepsand を完全に終了するにはどうすればよいですか?

左側のサイドバーの下部にある電源ボタンを使用して、**終了してデスクトップに戻る** を選択します。 **トレイに近い** がオンになっている場合でも、トレイ アイコンが削除され、ウィンドウが閉じられ、サンドボックスが停止されます。同じメニューには、**トレイに最小化** と、Docker Desktop を開始または再起動する Docker アクションがあります。終了すると、デフォルトで Docker Desktop も終了します。これは、サンドボックスが停止した後、他のコンテナが実行されていない場合に限ります。そのため、VM は常駐しません。 **設定→閉じる→Deepsandが終了するときはDocker Desktopを終了する** でオフになります。トレイの **サンドボックスを終了して停止する** も同じ規則に従います。代わりに、通常の閉じるボタンが **設定→終了** に続きます。

</div>
</details>

<details id="updates-tools-and-security" class="faq-category">
<summary><h2 class="faq-category-title">アップデート、ツール、セキュリティ</h2></summary>
<div class="faq-category-body">

### Deepsand を更新するにはどうすればよいですか?

**設定**、**アップデート** の順に開き、新しいバージョンがあるかどうかを確認します。リリース ビルドでは、署名された更新をダウンロードし、インストール後にアプリを再起動します。アップデートをインストールすると、サンドボックスの実行が停止します。

### コマンドラインインターフェイスはありますか?

はい。 `deepsandctl` は、`doctor`、`plan`、`run`、`watch`、`requests`、`network` などのヘッドレス コマンドを提供します。デスクトップ アプリと CLI は、`deepsand-core` の同じポリシー コードを共有します。

### セキュリティ問題を報告するにはどうすればよいですか?

セキュリティ上の問題については公開問題を開かないでください。リポジトリのセキュリティ報告チャネルを通じてメンテナに非公開で連絡し、問題を再現するのに十分な詳細を含めてください。

</div>
</details>

<script setup>
import { onBeforeUnmount, onMounted } from "vue";

function openHashedCategory() {
  const hash = window.location.hash;
  if (!hash) return;
  const target = document.querySelector(hash);
  const category = target?.closest?.("details.faq-category");
  if (category instanceof HTMLDetailsElement) category.open = true;
}

onMounted(() => {
  openHashedCategory();
  window.addEventListener("hashchange", openHashedCategory);
});

onBeforeUnmount(() => {
  window.removeEventListener("hashchange", openHashedCategory);
});
</script>
