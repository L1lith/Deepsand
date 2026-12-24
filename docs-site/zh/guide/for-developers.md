---
title: 在引擎盖下
description: Deepsand 背后的架构、隔离、权限流、网络和命令行工具。
---

# 在引擎盖下

此页面适用于想要了解系统技术形态的开发人员。如果您正在寻找通俗易懂的语言解释，请从 [Deepsand是什么？](./what-is-deepsand) 开始。

## 建筑学

Deepsand 是一个 Tauri 桌面应用程序，具有三个主要层：

- **窗户** 是一个 SolidJS 接口。它呈现状态并发送意图；它不决定政策。
- **金牛座层** 公开桌面命令并将相同的命令表面转换为远程客户端的环回 HTTP 服务器。
- **`deepsand-core`** 拥有规则。路径验证、`docker run` 计划、权限代理、出口代理、加密秘密存储和状态存储都位于此处。

桌面应用程序和命令行驱动程序 `deepsandctl` 使用相同的内核，因此它们不会在安全决策上出现分歧。

## 代理预览

当项目的解析模式启用时，MCP 桥会公开两个显示工具：`deepsand_present_html` 用于静态页面，`deepsand_show_image` 用于一张图像或轮播。 `deepsand_core::presentation`是代理和特权窗口之间的大门。

该模块清理 HTML、构建 iframe 文档及其 CSP、解析 `/workspace` 或授权内的图像路径、检查图像格式和总大小，并验证操作答案。该窗口在空沙箱 iframe 中呈现 HTML，并在其外部呈现本机操作。这两种工具都接受相同的本机控件：`actions` 用于按钮和文本字段，`questions` 作为一个可选注释或一系列问题的简写。演示答案携带任何键入的值、所选图像索引和轮播计数，并且它是模型的数据而不是权限决策。

显示工具具有每个项目的三态功能（默认/启用/禁用），并且不属于权限请求队列的一部分。 `Default` 首先通过自定义全局默认值进行解析，然后再通过 Deepsand 的内置默认值进行解析；图像显示的内置默认设置是打开的，HTML 预览是关闭的。明确的项目答案胜过两者。阻止一项会存储对该项目禁用的功能，并立即回答任何等待的演示。

## 一个项目，一个容器

每个项目都有自己的 Docker 容器和自己的状态卷。工程目录挂载在`/workspace`；其他主机目录需要显式授予。

`policy::plan_run` 在一个地方构建完整的 `docker run` argv。 “活动”选项卡显示确切的计划，包括安装、功能、网络模式和只读路径。

容器被故意约束：

- 根文件系统是只读的，具有 `/tmp` 和 `/run` 大小的 tmpfs 挂载。
- 响应假脱机和状态目录以只读方式安装。
- 容器运行时套接字按名称拒绝。
- 在 DeepCode 运行之前删除功能，并设置 `no-new-privileges`。
- 容器运行时套接字和其他禁止的安装无法关闭，而不是产生较弱的计划。

## 空闲、睡眠和恢复的请求

空闲是 `deepsand_core::idle` 中的一种资源决策，而不是安全决策。容器暂停五分钟；安静三十分钟，每个沙箱都已暂停，停止 Docker Desktop。第一阶段需要操作员安静的时钟和`runtime/bin/patch-deepcode-activity.mjs`编写的活动报告。当操作员安静时，待处理的弹出窗口使用请求自己的 RFC 3339 `created_at` 作为其时钟，并且 `note_popup_activity` 在弹出窗口内的指针或按键事件上重置该时钟。丢失、过时或繁忙的证据意味着沙箱保持清醒状态。

显式退出路径重用相同的机制。当 `AppSettings::stop_docker_on_quit` 打开时（默认），退出到桌面，托盘退出，并且真正的窗口关闭请求 Docker Desktop 停止； `shutdown_cleanup` 声称在每个会话和孤儿消失后请求一次，并在探测器不是 Docker Desktop 或容器库存非空时拒绝，因为 `docker desktop stop` 会结束机器上的每个容器。该请求是一个标志而不是退出挂钩，因此更新重新启动永远不会设置它。十五秒的等待限制了停止，并且相同的 `idle-docker-stopped` 标记使下一次启动报告 `idle_sleep` 并在第一次运行时启动 Docker Desktop。

在空闲会话停止之前，`stop_broker` 将其未应答的请求 ID 写入仅主机 `deferred-requests.json` sidecar。请求文件保留在假脱机中。在下一次运行时，将恢复最后一个对话，代理使用 `deferred: true` 重新宣布每个请求，并且 `deepsand_check_request` 仍然是收集器。回答恢复的弹出窗口会排队重播提示；一旦 CLI 处于非忙提示符，主机将其作为新用户轮次提交。挂起的 MCP 调用本身不会重播。请求文件无法声明 `deferred`，并且 sidecar 位于状态目录中，沙箱将其视为只读。

活动报告还包含 `turnBusy`，与 `busy` 分开：`busy` 包括后台进程，而 `turnBusy` 不包括后台进程，而 `promptReady` 仅在恢复的会话完成加载并且提示输入是活动表面时才为真。重播会等待 `turnBusy` 和 `promptReady`（有界）清除，因此保持运行的开发服务器不会停止排队的答案，并且半加载的 TUI 或本机问题表单永远不会被误认为是就绪提示。 `spawn_session` 将假脱机中已有的任何请求标记为在新 CLI 存在之前已推迟，因此从未运行过 `stop_broker` 的崩溃仍会以重播的形式提供操作员的答案。 MCP 超时补丁还会在恢复时过滤 Deepsand 提示工具调用 DeepCode 的尾随待处理批次，因此在操作员应答后，恢复的提示不会重新执行和重新打开。

## 启动、自动继续和容器清理

项目是否在启动时启动（`auto_resume_on_launch` / 每个项目 `resume_on_launch`）以及启动是否继续其对话（`auto_continue_on_start`，默认情况下打开，每个项目覆盖）是单独的决定。当使用`--last`时，启动路径通过`Docker::volume_session_index`（只读`/bin/cat`一次性容器）从状态卷读取DeepCode的`sessions-index.json`，选择具有最大`updateTime`的条目并应用`deepsand_core::deepcode_state::auto_continue_skip`。仅`processing`、`pending`和`failed`获得`/continue`； `completed`、`interrupted` 和操作员等待状态不会，并且不可读的索引会跳过而不是猜测。恢复的弹出答案、留在假脱机中的请求或 `manual-stop.json` 标记（通过 Ctrl+T、Esc、Stop 设置或终止 GUI 提示）也会跳过合成提示。仅当 `promptReady` 报告提示输入已准备好后，才会提交恢复的提示或弹出答案，文本和 Enter 分别发送，如果 CLI 将它们合并，则进行有限重试。

容器清理是针对启动进行序列化的。当`AppState::any_starting()`持有`begin_start`时，启动孤立清理和周期性扫描跳过，并且在重新检查之前都取`AppState::cleanup_gate`；起始路径保持 `check_host_sharing` 周围的门。在共享探针运行 `docker create` + `docker cp` 时删除绑定安装的容器可能会影响 Docker Desktop 的文件共享层，并且探针超时将为下次启动留下另一个过时的容器。 `Docker::remove_container` 返回容器是否确实消失，并且失败的移除会停止扫描，而不是为每个容器花费一条皮带。

## 附件、主机健康状况和终端输入

`attachments::dropped_file_dir` 是复制已删除文件的位置的单一规则：小文件转到 RAM 支持的 `/tmp/deepsand-incoming`，而高于 `TMPFS_ATTACHMENT_MAX_BYTES` (64 MiB) 的文件转到持久状态卷中的 `/home/deepcode/.deepcode/attachments`，因此大型上传不会耗尽容器的内存。首先返回 128 MiB 或以上的文件进行确认，并将外部项目和大文件警告合并到一个对话框中。上传到暂停的弹出窗口仅解冻主机副本的容器；粘贴或选取的字节上限为 25 MB。

`runtime/bin/patch-deepcode-prompt-input.mjs` 在历史导航中的参考中保留未发送的提示草稿，并解析 xterm 的修改删除序列，以便 `Ctrl+Delete` 和 `Ctrl+Backspace` 删除提示和自由文本答案视图中的整个单词。该窗口在 `Ctrl+F` 上添加一个浮动查找栏，并将键入的键路由到终端，除非另一个文本输入拥有该键盘。

`deepsand_core::deepseek_pricing`拥有DeepSeek官方主机检查及其UTC工作日峰值窗口； `get_deepseek_pricing` 以与启动相同的方式解析项目的凭据，并且标题图表将这些窗口转换为本地时间。峰值标记和 12 小时格式实时显示在窗口中，因此不涉及额外的提供商凭据或网络请求。

在 Windows 上，`host_health.rs` 读取内部版本号、最近的意外关闭事件和最后一次错误检查。 `deepsandctl doctor` 打印它们，应用程序在启动时记录警告，并在 Docker Desktop 支持的版本下方显示一个非阻塞警告对话框。

有关面向操作员的行为，请参阅 [桌面功能](./desktop)。

## 权限

沙箱可以请求更多访问权限，但无法授予它。将权限请求写入假脱机；主机代理验证它并暂停容器。操作员看到请求并做出决定。

批准目录请求会使用新的绑定安装重新创建容器并恢复会话。拒绝是两个答案之一，模型被告知：**不要再问** 是最终答案，而 **现在不要** 这次拒绝并表示模型稍后可能会再次询问。最终拒绝存储在项目中并由主机强制执行：不会为路径或其下的任何内容创建挂载，并且拒绝的主机将成为覆盖其子域的拒绝规则。权限中列出了阻止，并且可以在那里解除，因为没有回头路的决定是陷阱而不是选择。

对沙箱已有内容的请求会被拒绝并给出解释。没有自动批准路径，因为静默批准将意味着操作员从未给予同意。

DeepCode 通常对每个 MCP 工具调用设置 60 秒的限制。提示就是对话，因此运行时补丁 `runtime/bin/patch-deepcode-mcp-timeout.mjs` 使权限和预览工具免受该限制；每个其他 MCP 调用都会保留它。同一补丁从 `getTrailingPendingToolCallMessage` 中删除了这些提示工具，因此恢复的对话会将之前未应答的提示呼叫视为已中断，而不是再次运行。桥接器等待同一调用中的应答，并且中断的轮次会发送 `notifications/cancelled`，该轮次会撤回请求，因此弹出窗口不会超过其轮次的寿命。 `PENDING` 和 `deepsand_check_request` 仍然是迟到答案和恢复弹出窗口的后备。

## 秘密编辑

`deepsand_core::redaction` 根据项目的机密、应用程序范围的模型密钥和项目自己的密钥覆盖构建精确值匹配器。它匹配原始值、其 JSON 转义形式及其 URL/表单编码形式，最长的在前，并忽略短于八个字符的值。

主机将其应用于复制到沙箱中的文本文件。工作区中已有的文件永远不会被重写。该镜像的`runtime/bin/patch-deepcode-redact-model.mjs`包装了DeepCode的OpenAI `fetch`，从生成的`settings.json`中读取`deepsandRedactionNames`，并仅重写TLS之前的请求正文。 Authorization 标头保持不变，因为它是对模型调用进行身份验证的。

这是减少事故，而不是界限。它不包括转换后的值、非常短的值、二进制或压缩文件、另一个 HTTP 客户端或已经看到较早轮次的提供者。 `PENDING` 和权限处理仍然是单独的控制。

## 联网

网络策略有四种模式：

|模式|行为 |
| --- | --- |
| `none` |仅通过 Deepsand 出口代理的模型端点。 |
| `allowlisted` |模型端点、代理以及命名主机、地址和端口。 |
| `internet` |互联网访问，本地和私有范围被阻止在容器内。 |
| `full` |不受本地网络限制的互联网访问。 |

主机名条目由代理解析，代理拒绝私有、环回、链接本地和保留结果。地址条目由容器直接强制执行，这使得数据库客户端或其他非 HTTP 程序可以进行连接。命名端口仅在主机环回上发布。

## 秘密和更新

使用操作系统密钥库保存的密钥对秘密进行静态加密。它们通过环境文件传递到容器，而不是作为命令行值，并且仅在沙箱启动时注入。

发布版本在安装更新之前会验证签名的更新。签名密钥永远不会存储在存储库中。

## 命令行

`deepsandctl` 提供无头表面：

```bash
deepsandctl doctor
deepsandctl plan <project> --offline
deepsandctl run <project>
deepsandctl watch <project>
deepsandctl requests <project>
deepsandctl network <project> <mode>
```

`plan --offline` 在不启动容器的情况下打印确切的 `docker run` argv，这对于查看更改的策略很有用。

## 阅读更多

- [完整的安全模型](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [架构笔记](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [沙箱如何工作](./security)
