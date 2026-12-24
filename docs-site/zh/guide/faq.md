---
title: 常见问题
description: 关于项目、权限、数据和更新的简短回答。
outline: false
aside: false
---

# 常见问题

选择一个类别将其打开。每个部分都可以再次关闭。

<div class="faq-topics">
<a class="faq-topic" href="#privacy-files-and-data">
<span class="faq-topic-number">01</span>
<span class="faq-topic-title">隐私、文件和数据</span>
<span class="faq-topic-copy">沙箱可以看到什么，你的对话在哪里，以及拨款会改变什么。</span>
</a>
<a class="faq-topic" href="#models-keys-and-secrets">
<span class="faq-topic-number">02</span>
<span class="faq-topic-title">模型、密钥和秘密</span>
<span class="faq-topic-copy">选择模型，支付更少，思考努力，并将凭证排除在模型请求之外。</span>
</a>
<a class="faq-topic" href="#running-projects-and-docker">
<span class="faq-topic-number">03</span>
<span class="faq-topic-title">运行项目和Docker</span>
<span class="faq-topic-copy">Docker恢复、离线使用以及为什么沙箱或Docker Desktop进入睡眠状态。</span>
</a>
<a class="faq-topic" href="#previews-and-permissions">
<span class="faq-topic-number">04</span>
<span class="faq-topic-title">评论和权限</span>
<span class="faq-topic-copy">助手的预览、问题表单以及保持沙箱静止的请求。</span>
</a>
<a class="faq-topic" href="#terminal-and-quitting">
<span class="faq-topic-number">05</span>
<span class="faq-topic-title">终端与退出</span>
<span class="faq-topic-copy">换行、复制和中断、附件以及不隐藏进程的离开。</span>
</a>
<a class="faq-topic" href="#updates-tools-and-security">
<span class="faq-topic-number">06</span>
<span class="faq-topic-title">更新、工具和安全</span>
<span class="faq-topic-copy">更新应用程序、使用命令行并负责任地报告安全问题。</span>
</a>
</div>

<details id="privacy-files-and-data" class="faq-category">
<summary><h2 class="faq-category-title">隐私、文件和数据</h2></summary>
<div class="faq-category-body">

### DeepCode 是否看到我的主目录？

不会。沙箱会看到位于 `/workspace` 的项目目录以及您明确授予的目录。主机文件系统的其余部分未安装。

### 当我批准目录请求时会发生什么？

Deepsand 将目录添加为授权，重新创建附加了新挂载的容器，并恢复 DeepCode 会话。正在运行的沙箱在不重新创建的情况下无法获得绑定安装。

### 我的对话存储在哪里？

对话历史记录、会话、附件和生成的技能位于每个项目的 Docker 卷中。磁盘上的项目文件夹仅包含您的代码和文件。

从 Deepsand 中删除项目不会删除该卷。擦除项目的 DeepCode 数据会删除该卷，但不会影响项目文件夹。

</div>
</details>

<details id="models-keys-and-secrets" class="faq-category">
<summary><h2 class="faq-category-title">模型、密钥和秘密</h2></summary>
<div class="faq-category-body">

### API 密钥和秘密存储在哪里？

秘密使用操作系统密钥库保存的密钥进行静态加密，并且仅在沙箱启动时作为环境变量注入沙箱中。界面显示名称和长度，而不显示存储的值。

凭证也可以从主机 DeepCode 配置继承。它们不会复制到项目文件夹中。

### 秘密是否发送到模型？

在离开沙箱之前，已知的项目秘密和模型 API 密钥将在模型请求正文中替换为 `[SECRET REDACTED]`。 Deepsand 复制的文本文件以相同的方式进行编辑。这捕获了代理回显令牌或附加 `.env` 文件的常见事故，但这并不能保证：转换后的值或非常短的值、二进制或压缩文件以及不通过模型客户端的请求仍然可以通过。输入模型请求时，工作区文件内容会被编辑；磁盘上的文件没有改变，因此本地工具仍然可以使用它。

### 每个项目可以使用不同的模型吗？

是的。项目可以继承主机配置或覆盖其自己的设置中的模型、基本 URL 和凭据。标头选择器还可以为项目选择一个模型； **遵循配置** 表示该项目没有 pin 1。

### 我应该使用哪种模型来降低成本？

对于大多数任务，请使用闪存模型。 Deepsand 默认为 `deepseek-v4-flash`，这是日常编码、解释和编辑的更便宜的选择。保留 `deepseek-v4-pro` 用于闪存明显遇到困难或需要其额外功能的工作，因为专业型号的运行成本更高。

从项目标题或使用 DeepCode 终端中的 `/model` 切换模型。如果您是第一次尝试 Deepsand，请从 Flash 开始，只有当您有需要它的任务时才转到专业版。

### 标题中的峰值定价徽章是什么？

当项目使用 DeepSeek 自己的 API 端点 (`api.deepseek.com`) 时，标题在 DeepSeek 的峰值窗口期间显示 **DeepSeek 激增定价**，否则显示 **DeepSeek 非高峰时段**。工作日高峰时段为 01:00–04:00 UTC 和 06:00–10:00 UTC；周末和中国公众假期属于非高峰期，但不跟踪中国假期日历。使用其他提供商的基本 URL 的项目不会显示徽章。

将鼠标悬停在徽章上可查看您当地时区的每日小时图表，或单击将其固定。时间采用 12 小时 AM/PM 形式，仅在非零时显示分钟，今天行上的明亮标记显示当前时间。参见 [桌面功能](./desktop#deepseek-pricing-indicator)。

### 思维滑块有什么作用？

思考滑块位于项目标题中模型选择器的旁边。它控制模型在回答之前进行多少推理。

|停止|这意味着什么 |
| --- | --- |
| **离开** |回答之前不要思考。最快，但最不小心。 |
| **快的** |一点思考，进行小的、明确的编辑。 |
| **均衡** |适度的思考。中间的停止点和实际工作的合理默认值。 |
| **深的** |像模型一样努力思考。最慢也最贵。 |
| **默认** |服从主机`settings.json`；如果它什么也没说，DeepCode 就会回到平衡状态。 |

对于大多数任务，请将滑块保持在 **均衡** 上。这是中间设置，它可以提供良好的结果，而无需为每个请求进行最慢、最昂贵的推理。仅针对真正困难的问题才转向 **深的**，并使用 **离开** 或 **快的** 进行小型、可预测的编辑。

### Deepsand 只能与 DeepSeek 配合使用吗？

否。DeepSeek 是默认值，因为它是 Deepsand 附带的模型和端点，但 Deepsand 使用模型名称、基本 URL 和 API 密钥配置 DeepCode CLI。您可以将其指向公开 CLI 可以调用的 API 的另一个提供程序，通常是 OpenAI 兼容端点。

在 **设置** 或项目自己的凭据中设置提供程序的基本 URL 和模型，并将该提供程序的 API 密钥存储在同一位置。沙箱的网络策略还必须允许提供商的端点。

</div>
</details>

<details id="running-projects-and-docker" class="faq-category">
<summary><h2 class="faq-category-title">运行项目和Docker</h2></summary>
<div class="faq-category-body">

### 如果 Docker Desktop 未运行或停止响应怎么办？

如果没有 Docker 引擎，Deepsand 无法启动沙箱。如果Docker Desktop停止，按**跑步**启动它并等待发动机；状态条显示它正在启动，而不是要求您自己启动守护进程。 Deepsand 重新检查窗口何时重新获得焦点。

有时 Docker Desktop 仍在运行，但其引擎已停止响应。重新启动 Deepsand 并不能解决这个问题； Docker Desktop本身需要重新启动。

Docker 还可以应答其控制平面（`version`、`ps`、`create`），同时其文件共享层停止为 Deepsand 的安装探针后面的 `docker cp` 调用提供服务。探测器等待 15 秒，然后报告容器运行时没有应答，而不是责怪目录。 Deepsand 在启动过程中阻止容器清理运行，因此删除陈旧的容器无法与探针竞争并楔入同一层。

- **当应用程序内控件出现时，请使用它。** 如果Deepsand检测到Docker Desktop，则在状态条或终端警告中显示**重启Docker Desktop…**。该控件重新启动 Docker 引擎，包括它在 Windows 上使用的 WSL 进程，并等待容器可以再次启动。
- **Windows:** 右键单击通知区域中的 Docker 鲸鱼，然后选择 **重新启动**。如果缺少该选项，请打开 Docker Desktop，选择 **故障排除**，然后选择 **重启Docker Desktop**。
- **macOS:** 单击菜单栏中的 Docker 鲸鱼并选择 **重新启动**。
- **Linux:** 打开Docker Desktop菜单，选择**故障排除**，然后选择**重启Docker Desktop**。如果您使用 Docker Engine 而不是 Docker Desktop，请重新启动其服务，例如 `sudo systemctl restart docker`。

重启Docker Desktop会结束机器上的所有容器，包括与Deepsand无关的容器。 Deepsand 提供重新启动，但不会自动执行。请参阅 [Docker的故障排除文档](https://docs.docker.com/desktop/troubleshoot-and-support/troubleshoot/) 了解特定于平台的菜单。

在 Windows 上，Docker Desktop 需要 Windows 10 22H2（内部版本 19044）或更高版本。如果 Deepsand 警告此构建不受支持或主机有意外关闭的历史记录，则这是主机问题而不是项目失败； `deepsandctl doctor` 打印 Windows 版本、最近的意外关闭记录和最后一次错误检查。该警告永远不会阻止启动，并且可以在 **设置 → 行为** 中关闭。

### 当Deepsand打开时如何让项目返回？

**设置 → 行为**中的两个开关控制启动：

- **启动后恢复项目**（默认关闭）启动Deepsand上次关闭时正在运行的项目。 **权限** 中的每个项目 **发布时** 开关仅启动该项目。
- 当任何启动恢复与 `--last` 的早期对话时，**启动时自动继续**（默认情况下打开）会发送 `/continue`，因此可以在没有提示的情况下继续完成未完成的工作。

在发送`/continue`之前，Deepsand从项目卷中读取DeepCode自己的会话状态。它仅继续未完成的转弯（`processing`、`pending` 或 `failed`）。 `completed` 任务被单独保留，`interrupted` 记录故意停止，并且等待您回答的会话（`waiting_for_user`、`ask_permission`、`permission_denied`）不会被给予合成轮次。当没有较早的对话时，当您自己停止最后一次运行（`Ctrl+T`、`Esc`、**停止** 或 **终止代理运行**）时，当恢复的弹出答案已排队时，当会话位于恢复的 GUI 提示上时，或者当权限或预览弹出窗口正在等待您的答案时，也会跳过它。 Deepsand 在提交 `/continue` 或排队的答案之前等待，直到恢复的 CLI 加载其提示输入，并保留键入的输入，直到提交完成。每个项目都可以覆盖 **权限 → 启动时**（**使用全局设置**、**永远继续** 或 **从不自动继续**）中的全局自动继续设置。自动继续会启动沙箱并可能花费模型代币，因此可以关闭全局设置。

### 我可以在没有互联网连接的情况下使用Deepsand吗？

该模型需要它的端点。使用 `none` 网络模式，只有该端点可通过 Deepsand 代理访问。除非您允许它们所需的主机，否则软件包安装和其他网络访问将会失败。

### 为什么沙箱暂停或Docker Desktop进入睡眠状态？

安静五分钟后，Deepsand 暂停沙箱以节省 CPU。安静三十分钟后，当每个沙箱都已暂停时，它会停止 Docker Desktop 以释放 VM 的内存。与弹出窗口交互算作活动，因此读取或填写内容不会触发空闲计时器。项目列表显示**闲置的**或**握住**，Docker状态显示**Docker 睡着了**并带有开始按钮；下一次运行会自动唤醒它。

</div>
</details>

<details id="previews-and-permissions" class="faq-category">
<summary><h2 class="faq-category-title">审阅和权限</h2></summary>
<div class="faq-category-body">

### 什么是 HTML 预览和图像显示？

他们让助手在 Deepsand 窗口中显示某些内容，而不是仅在终端中进行描述：静态页面模型、屏幕截图、图表或图像轮播。默认开启图像显示； HTML 预览默认处于关闭状态。 **工具 → 代理界面** 中每个都有三个答案：**默认**、**启用** 和 **残疾人**。 **默认** 遵循 **设置 → 新项目默认值** 中的自定义全局默认值，然后是 Deepsand 的内置默认值，以及项目自己的 **启用** 或 **残疾人** 选择获胜。

HTML 预览在主机上经过清理，不运行 JavaScript，并且无法从您的计算机加载远程页面或文件。图像预览接受项目或共享文件夹中的 PNG、JPEG、GIF 和 WebP。轮播最多可容纳 12 张图像，可使用箭头、点或箭头键浏览。

助手可以添加按钮、文本字段、图像字段和文件字段，并且任何一种预览都可以带有简短的问题形式：一个可选的评论或一起提交的一系列问题。它们是可选的，它们的标签是助手自己的措辞。图像和文件字段接受本机选择器或拖放；可以授予删除的文件夹读取或读/写访问权限，或将其复制到沙箱的临时传入文件夹中。预览答案不是权限：它从不授予文件夹、网络目标或机密。使用 **……** 菜单终止当前代理运行或阻止项目的显示功能；阻止是最终的，直到您在“工具”中将其重新打开为止。完整流程请参见 [桌面功能](./desktop)。

### 为什么 HTML 预览中的按钮不执行任何操作？

它们是静态页面的一部分，而不是实时控件。 JavaScript 被故意禁用，因此代理无法在 Deepsand 的特权窗口中运行代码。如果助手想要选择，它必须在预览下方添加主机渲染的按钮、文本字段或问题表单；这些是发送答案的控件。

### 当 Deepsand 关闭时，打开的预览或权限请求会发生什么？

Deepsand 对其进行缓存。在下一次运行时，它将恢复上次对话并重新打开带有 **从先前的会话恢复** 注释的弹出窗口。回答它会将决定反馈到恢复的对话中；旧的容器内工具调用永远不会重新执行，因此在您应答后弹出窗口不会重新打开。 Deepsand 等待，直到恢复的 CLI 报告其提示输入已准备好，然后提交排队的答案，如果第一次提交已合并，则重试，因此停止的进程不会丢失工作。提交期间输入的内容将被保存并随后交付。恢复的弹出答案后面不会出现自动 `/continue`；答案已经是延续。

</div>
</details>

<details id="terminal-and-quitting" class="faq-category">
<summary><h2 class="faq-category-title">终端与退出</h2></summary>
<div class="faq-category-body">

### 如何在提示中添加换行符？

在您想要中断的位置按 `Shift+Enter` 或 `Ctrl+J`。 `Enter`单独发送提示。粘贴的多行文本将在其换行符完好无损的情况下插入，而不是一次发送一行。

### Ctrl+C 现在做什么？

它复制终端选择。如果没有选择，它什么也不做，也不会中断。使用`Ctrl+T`中断正在运行的转弯或命令； `Esc` 也会中断当前模型的转动。 `Ctrl+Shift+C` 是另一个复制快捷方式。

中断回合还会撤回该回合正在等待的任何权限请求或预览，因此弹出窗口不会比请求它的对话持续时间更长。

### 如何搜索终端？

按 `Ctrl+F`。终端上打开一个查找栏并获取键盘焦点；键入会突出显示回滚中的每个匹配项并显示当前位置和总数。 `Enter` 移动到下一场比赛，`Shift+Enter` 移动到上一场比赛，`Esc` 关闭栏并将焦点返回到之前的位置。打开或关闭该栏不会调整终端的大小。

`Ctrl+Delete` 和 `Ctrl+Backspace` 删除提示和自由文本问题答案中的下一个或上一个单词。如果您按 `Up` 浏览提示历史记录，然后按 `Down` 返回到最新条目，则您输入的所有未发送草稿都会被恢复。

### 我可以使用普通的 shell 吗？

是的。在终端上方，从 **代理人** 切换到 **壳**。 Shell 模式在同一运行容器中以沙箱用户身份打开 `bash -l`，项目位于 `/workspace` 并具有相同的授权。它对于检查文件或运行命令而不询问模型很有用。代理保留自己的进程和对话，切换回来会重新绘制终端而不是将其留空。 shell 仍然位于只读根和权限边界内，因此它无法安装包或访问容器尚未拥有的任何内容。

### 如何附加屏幕截图或文件？

将一个或多个文件或文件夹拖到终端上，或使用 `Ctrl+V` 粘贴屏幕截图或文件。 Deepsand 将沙箱路径以文本形式插入到提示中；检查后按 `Enter` 发送。项目内的文件或授予的文件夹在沙箱已看到的地方被引用。确认后，来自其他任何地方的小文件将被复制到临时传入文件夹中，并且 **不要再警告我** 选择位于 **设置 → 行为** 中。删除的文件夹可以在读授权、读/写授权、复制或取消之间进行选择；取消会将提示文本保留在原处。

大于 64 MiB 的文件将转到沙箱的持久状态卷中的磁盘支持的附件文件夹，而不是 RAM 支持的 `/tmp`。 128 MiB 或更大的文件会在复制前显示其大小并要求确认；当两者都适用时，同一个对话框可以处理项目外部的问题。粘贴或拾取的文件的上限为 25 MB。放置在项目文件夹中的非常大的文件在 `/workspace` 中已经可见，根本不需要复制。

### 如何彻底退出Deepsand？

使用左侧边栏底部的电源按钮并选择 **退出到桌面**。即使 **靠近托盘** 打开，它也会删除托盘图标、关闭窗口并停止沙箱。同一菜单具有 **最小化到托盘** 和启动或重新启动 Docker Desktop 的 Docker 操作。退出也会默认退出 Docker Desktop，在沙箱停止后且仅当没有其他容器正在运行时，因此虚拟机不会保持常驻状态； **设置→关闭→当Deepsand退出时退出Docker Desktop** 将其关闭。托盘的**退出并停止沙箱**遵循相同的规则。 **设置→关闭** 后面的是正常关闭按钮。

</div>
</details>

<details id="updates-tools-and-security" class="faq-category">
<summary><h2 class="faq-category-title">更新、工具和安全</h2></summary>
<div class="faq-category-body">

### 如何更新Deepsand？

打开 **设置**，然后打开 **更新**，然后检查是否有更新版本。发布版本会下载签名的更新并在安装更新后重新启动应用程序。安装更新会停止运行沙箱。

### 有命令行界面吗？

是的。 `deepsandctl` 提供无头命令，例如 `doctor`、`plan`、`run`、`watch`、`requests` 和 `network`。桌面应用程序和 CLI 在 `deepsand-core` 中共享相同的策略代码。

### 如何报告安全问题？

不要针对安全问题公开发布问题。通过存储库的安全报告渠道私下联系维护人员，并提供足够的详细信息来重现问题。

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
