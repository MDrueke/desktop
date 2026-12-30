# Writing help: the user's own model (on this computer, their API key, or their installed
# Claude Code or Codex) summarizing, translating and editing mail. Settings › AI, the
# reader's card, and what went wrong.

## Where requests go

ai-provider-local = 在这台{ -device }上
ai-provider-anthropic = Anthropic API
ai-provider-openai = OpenAI API
ai-provider-gemini = Gemini API
ai-provider-custom = 其他服务
ai-provider-claude-code = Claude Code
ai-provider-codex = Codex
ai-provider-antigravity = Antigravity
# The card's line naming where it ran, before the model: "On this Mac · qwen3.5:9b".
ai-source-local = 在这台{ -device }上

## Settings › AI

settings-tab-ai = AI
settings-ai-on = 写作辅助
settings-ai-on-detail = 由你选择的模型来总结、翻译和修改。Nimbra 没有自己的服务器：请求只会发往你选择的地方。
settings-ai-missing-model = 请在下方选择一个模型。在此之前，写作辅助不会出现在你的邮件中。
settings-ai-missing-key = 请在下方添加你的 API 密钥。在此之前，写作辅助不会出现在你的邮件中。
settings-ai-missing-program = 程序没有安装在 Nimbra 查找的位置。请安装并登录，或选择其他提供方。在此之前，写作辅助不会出现在你的邮件中。
settings-ai-missing-address = 此地址无法使用：需要 https，或指向 localhost 的普通 http。修正之前，写作辅助不会出现在你的邮件中。
settings-ai-provider = 请求发往何处
settings-ai-provider-label = 提供商
settings-ai-stays-local = 留在这台{ -device }上：你的邮件不会发送到任何地方。
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-sends-to = 会将你询问的邮件，以及 Nimbra 为回答你的问题而找到的邮件，发送给 { $provider }，并适用其条款。
settings-ai-voice = 像我一样写
settings-ai-voice-detail-local = 向模型展示最多 10 封你发送过的邮件，让它写的内容更像你。这些邮件留在这台{ -device }上。
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-voice-detail = 向模型展示最多 10 封你发送过的邮件，让它写的内容更像你。这些邮件会随请求发送给 { $provider }。
settings-ai-address = 地址
settings-ai-address-local-detail = Ollama、LM Studio、llama.cpp 或 Jan 在这台{ -device }上监听的地址。
settings-ai-address-detail = 该服务兼容 OpenAI 的地址，以 https:// 开头。
settings-ai-address-invalid = 请使用 https:// 地址，或这台{ -device }上的 http:// 地址。
settings-ai-detecting = 正在查找 Ollama 和 LM Studio…
# { $runtimes }: the names of what answered, "Ollama, LM Studio".
settings-ai-detected = 正在运行：{ $runtimes }
settings-ai-detected-none = 常用地址上没有正在运行的服务。
settings-ai-install-hint = 安装 Ollama 或 LM Studio，然后下载一个模型，例如 qwen3.5:9b 或 gemma4:12b。
settings-ai-key = API 密钥
settings-ai-key-placeholder = 粘贴你的 API 密钥
settings-ai-key-detail = 保存在{ -secrets }中，不会再次显示。
settings-ai-key-optional = 仅在服务要求时填写。保存在{ -secrets }中。
settings-ai-key-saved = 已保存在{ -secrets }中。
settings-ai-key-elsewhere = 已保存的密钥用于 { $address }，不会发送给此服务。如果此服务要求密钥，请粘贴它的密钥。
settings-ai-key-save = 存储
settings-ai-key-forget = 移除
settings-ai-model = 模型
settings-ai-model-default = 默认
settings-ai-model-detail = 该提供商为你提供的模型。
settings-ai-models-loading = 正在载入模型…
settings-ai-models-unavailable = 没有模型
settings-ai-models-none = 它没有提供任何模型。
settings-ai-models-none-local = 还没有模型。先下载一个，然后刷新。
settings-ai-models-no-runtime = 没有正在运行的服务。启动 Ollama 或 LM Studio，然后刷新。
settings-ai-models-no-key = 请先存储你的 API 密钥。
settings-ai-models-refused = 密钥被拒绝。
settings-ai-refresh = 刷新
settings-ai-limit = 回答长度上限
settings-ai-limit-detail = 模型一次回答最多可写的量，以 token 计，包括它的思考。如果回答没写完就停了，请调高。
settings-ai-cli-program = 程序
settings-ai-cli-missing = 未找到。请安装并登录，然后重新打开此处。
settings-ai-cli-model-detail = “默认”是 Claude Code 选择的模型。其他选项始终是该类型的最新模型。
settings-ai-codex-model-detail = 由 Codex 为你选择的模型。
settings-ai-claude-code-note = 通过你自己的 Claude Code 运行，使用你的 Claude 套餐，并适用 Anthropic 的条款。Nimbra 从不读取你的登录信息，也不向它提供任何工具。
settings-ai-codex-note = 通过你自己的 Codex 运行，使用你的 ChatGPT 套餐或密钥，并适用 OpenAI 的条款。Nimbra 从不读取你的登录信息，如果它试图使用工具，Nimbra 会将其停止。
settings-ai-gemini-note = 请在 Google AI Studio 中，从已开启结算的 Cloud 项目获取密钥。在 Google 的免费层级，你发送的内容可能被用于改进 Google 的产品，并可能由其审核人员阅读。
settings-ai-antigravity-model-detail = 你的 Antigravity 提供的模型。“默认”是它自己选择的模型。
settings-ai-antigravity-note = 通过你自己的 Antigravity 运行，使用你的 Google 账号或密钥，并适用 Google 的条款。Nimbra 从不读取你的登录信息，如果它试图使用工具，Nimbra 会将其停止。需要 1.5.1 或更高版本。
settings-ai-try = 试一试
settings-ai-try-detail = 让它修改一个短句，检查它能否回答。
settings-ai-try-button = 试试
settings-ai-try-running = 正在询问…
# { $answer }: the model's answer.
settings-ai-try-worked = 可以使用：“{ $answer }”
settings-ai-facts = 工作原理
settings-ai-fact-server = Nimbra 没有 AI 服务，中间也没有服务器：它使用你自己的密钥或登录信息，直接与你选择的提供商通信。
settings-ai-fact-review = 模型不会发送、移动或更改任何内容。每个回答都会先给你看，由你决定保留什么。
settings-ai-fact-tools = 模型只会收到你询问的文本，或 Nimbra 为回答你的问题而找到的邮件：没有工具，也没有文件。

## The reader's card

ai-card-summary = 摘要
# { $language }: the language's own name, "Deutsch".
ai-card-translation = 翻译 · { $language }
ai-card-thinking = 正在思考…
# After the model's name, on an answer written like the user's own emails ("Haiku · like 8 of your emails").
ai-card-voice = { $count ->
   *[other] 参考了你的 { $count } 封邮件
}
ai-card-copy = 拷贝
ai-card-again = 重试
ai-card-close = 关闭
ai-card-open-settings = 打开设置
# { $provider }: a company ("Anthropic") or a service's address.
ai-card-notice = 这会将对话发送给 { $provider }，并适用其条款。只会询问你一次。
ai-card-continue = 继续
ai-card-cancel = 取消
ai-menu-summarize = 总结
ai-menu-translate = 翻译邮件
ai-menu-translate-to = 翻译为…
ai-language-search = 搜索语言
# The last row of the list of languages while the search names none of them:
# { $language } is what was typed, used as the language.
ai-menu-translate-typed = 翻译为“{ $language }”
ai-review-go = 开始

## The composer's writing help: ⌘J's menu and the card above the message

ai-compose-tip = 写作辅助
ai-menu-write = 撰写…
ai-menu-tone = 更改语气…
ai-menu-ask = 修改…
ai-menu-back = 返回
ai-action-write = 撰写
ai-action-reply = 回复
ai-action-improve = 润色
ai-action-fix-grammar = 修正语法
ai-action-shorten = 缩短
ai-action-expand = 扩写
ai-action-ask = 修改
ai-tone-friendlier = 更友好
ai-tone-more-formal = 更正式
ai-tone-more-direct = 更直接
ai-tone-more-confident = 更自信
ai-card-title = 写作辅助
ai-ask-write = 要写些什么？
ai-ask-ask = 要改些什么？
# { $provider }: a company ("Anthropic") or a service's address.
ai-review-notice = 这会将你写的内容以及你回复的对话发送给 { $provider }，并适用其条款。只会询问你一次。
# The same, with Settings › AI › Write like me on.
ai-review-notice-voice = 这会将你写的内容、你回复的对话，以及最多 10 封你以前发送的邮件（作为你写作方式的示例）发送给 { $provider }，并适用其条款。只会询问你一次。
ai-review-nothing = 请先写点内容，或选择要修改的文本。
ai-review-replace = 替换
ai-review-insert = 插入
ai-review-apply-tip = 放入邮件
ai-review-stop = 停止
ai-review-discard = 丢弃

## Fix grammar, in the message itself: the bar over it, and each correction's own box

ai-fix-word = 一处更正
ai-fix-working = 正在更正…
ai-fix-previous = 上一处更正
ai-fix-next = 下一处更正
ai-fix-original = 原文
ai-fix-reject = 拒绝
ai-fix-accept = 接受
ai-fix-accepted = 已接受更正
ai-fix-rejected = 已恢复原文
ai-fix-none = 未发现错误
ai-fix-put-back = 还原
ai-fix-correct = 更正
ai-fix-count = { $count } 处更正

# The same, once writing help changed the message any other way (shorter, as asked, translated)
ai-edit-word = 一处修改
ai-edit-previous = 上一处修改
ai-edit-next = 下一处修改
ai-edit-accepted = 已接受修改
ai-edit-none = 没有需要修改的地方
ai-edit-count = { $count } 处修改

## What went wrong (`AiError`)

ai-error-not-set-up = 写作辅助尚未设置：请在“设置 › AI”中选择提供商和模型。
ai-error-bad-endpoint = 无法使用该地址。请使用 https://，只有这台{ -device }上的地址才能使用 http://。
ai-error-unreachable = 没有回应。模型是否正在运行？你是否在线？
ai-error-unauthorized = 密钥或登录被拒绝。
ai-error-rate-limited = 提供商繁忙，或已达到你套餐的限额。请稍后重试。
ai-error-no-such-model = 该模型不可用。请在“设置 › AI”中选择其他模型。
ai-error-too-long = 内容太长，该模型无法处理。
ai-error-provider = 提供商这次无法回答。
ai-error-bad-answer = 无法读取回答。
ai-error-cli-missing = 该程序未安装在 Nimbra 查找的位置。
ai-error-cli-signed-out = 尚未登录。请先在终端中打开它并登录。
ai-error-tool-refused = 它试图使用工具，因此 Nimbra 已将其停止。
ai-error-cli-outdated = 这个版本对 Nimbra 来说太旧了。请更新后再试。
ai-error-cli-extras = 它设置了钩子或 MCP 服务器，可能在 Nimbra 能停止它们之前就运行。请移除它们，或选择其他提供商。
ai-error-timed-out = 未能及时回答。
ai-error-cancelled = 已停止。

## An answer stopped at the limit (Settings › AI) before it was finished

# { $limit }: the limit in tokens, its thousands grouped ("10,000"); always a round number of thousands.
ai-limit-reached = 回答达到了 { $limit } token 的上限，没写完就停了。
ai-limit-change = 更改上限

## The panel beside the mail (ask_panel.rs)

ask-title = 提问
ask-placeholder = 要找的邮件，或一个问题…
# The field once something was asked: a correction ("no, the whole year") or another question.
ask-placeholder-next = 补充说明，或问点别的…
# Over questions about the email that is open. { $subject }: its subject.
ask-about-open = 关于“{ $subject }”
# Over questions about every email.
ask-about-all = 在所有邮件中
ask-new = 新对话
ask-send = 提问
ask-stopped = 已停止。
ask-suggest-find = 找出上个月的发票
ask-suggest-week = 这周收到了什么重要邮件？
ask-suggest-todo = 我需要做什么？
ask-suggest-reply = 起草一封回复
ask-needs-model = 请在“设置 › AI”中选择负责回答的模型。
# { $provider }: a company ("Anthropic") or a service's address.
ask-notice = 你的问题会发送给 { $provider }，并受其条款约束。如果需要阅读邮件才能回答，这些邮件也会一并发送。此提示只会出现一次。
ask-replying = 回复已打开。建议的文字会写在其中：发送前请先读一遍。
ask-reply-busy = 请先写完或关闭你正在写的邮件。
# The model's answer could not be used.
ask-unclear = 模型没有理解。请重试，或换个说法。
ask-looking = 正在搜索…
ask-found = { $n ->
   *[other] 找到 { $count } 封邮件，已显示在列表中。
}
ask-found-about = 找到约 { $count } 封邮件，已显示在列表中。
ask-found-none = 没有找到邮件。
ask-wider-dates = 搜索所有日期
ask-wider-words = 不带这些词搜索
ask-read = { $count ->
    [0] AI 没有阅读任何邮件
   *[other] AI 阅读了 { $count } 封邮件
}
# When not all that was found was read. { $found }: how many were found.
ask-read-of = AI 阅读了 { $count } 封邮件，共找到 { $found } 封
# { $found }: how many were counted, and there are more.
ask-read-of-more = AI 阅读了 { $count } 封邮件，共找到超过 { $found } 封
# A button: has the AI read { $count } more of the emails found, and answer again.
ask-read-more = 再阅读 { $count } 封
# A button: opens a reply to { $name }, who wrote the email the answer comes from.
ask-reply-to = 回复 { $name }
# { $provider }: the company whose model was asked, such as Anthropic.
ask-sealed = { $count ->
   *[other] 找到的邮件中有 { $count } 封已加密，未发送给 { $provider }。回答可能不完整。
}
# { $what }: what was looked for, as the ask-with- messages say it: "from Orange, “invoice”".
ask-step-searched = 搜索：{ $what }
ask-step-read = 正在阅读“{ $subject }”
ask-with-word = “{ $word }”
ask-with-from = 来自 { $who }
ask-with-to = 发给 { $who }
ask-with-person = 与 { $who } 往来
ask-with-subject = 主题“{ $word }”
ask-with-attachment = 带附件
ask-with-since = { $day } 起
ask-with-before = { $day } 之前
ask-with-not = 排除 { $what }
ask-with-or = 或
