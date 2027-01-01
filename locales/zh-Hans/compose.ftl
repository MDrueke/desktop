# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = 新邮件
compose-reply = 回复
compose-pill-draft = 草稿

# Fields
compose-from = 发件人
compose-from-tip = 从其他地址发送
compose-add-account = 添加账户
compose-to = 收件人
compose-cc = 抄送
compose-bcc = 密送
compose-subject = 主题
compose-body-placeholder = 撰写你的邮件…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = 抄送 密送
compose-add-cc-bcc = 添加抄送和密送
compose-hide-cc-bcc = 隐藏抄送和密送
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = 显示地址栏
compose-hide-addresses = 隐藏地址栏
compose-moving-attachments = 正在移动附件…

# The formatting toolbar (tooltips).
compose-format-bold = 粗体
compose-format-italic = 斜体
compose-format-underline = 下划线
compose-format-link = 链接
compose-format-bullets = 项目符号列表
compose-format-numbers = 编号列表
compose-format-quote = 引用
compose-format-clear = 清除格式

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = 弹出
compose-dock = 放回对话下方
compose-open-window = 在单独窗口中打开
compose-close = 关闭
compose-back-into-window = 放回窗口

# Attachments
compose-attach = 附件
compose-attach-files = 添加附件
compose-preview-file = 预览
compose-remove-file = 移除
compose-files-fold = 显示一行
compose-files-unfold = 显示所有附件
compose-no-folders = 无法附加文件夹。请先将其压缩。
compose-too-large = 附件总大小上限为 25 MB。
compose-paste-picture-failed = 无法粘贴该图片。
compose-paste-file-failed = 无法读取拷贝的文件。

# The bottom row: what is happening, and its buttons.
compose-status-sending = 正在发送…
compose-status-saving = 正在存储…
compose-status-saved = 已存储到草稿
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = 已存储在本地
compose-status-sample = 示例模式：不会发送任何内容。
# The account it would be sent from is signed out.
compose-status-signed-out = 请重新登录后再发送。
compose-status-drop = 将文件拖到此处以添加附件。
compose-discard-draft = 丢弃草稿
compose-send-later = 稍后发送
compose-send-later-tip = Nimbra 运行时从这台{ -device }发送
compose-send = 发送

# Asked when a composer with something written is closed.
compose-save-title = 要存储此草稿吗？
compose-save-detail = 将其保留在草稿中以便稍后完成，或丢弃你撰写的内容。
compose-discard = 丢弃
compose-cancel = 取消
compose-save-draft = 存储草稿

# Notices and errors
compose-draft-discarded = 草稿已丢弃
compose-draft-saved = 草稿已存储
compose-desk-busy = 请先在那个窗口中完成邮件，然后再放回这封邮件。
compose-not-connected = 该账户尚未连接。请稍后再试。
compose-sample-mode-drafts = 示例模式：不会存储草稿。
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = 未存储草稿：{ $error }
compose-not-deleted = 未删除草稿：{ $error }
compose-from-not-changed = 未更改发件人：无法读取附件（{ $error }）。
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = “{ $subject }”需要处理：{ $error }
compose-still-saving = 该草稿仍在存储中。请稍后再试。
compose-draft-deleted-elsewhere = 此草稿已在另一台设备上删除。继续撰写即可将其存储为新草稿。
compose-draft-gone-on-send = 未发送：此草稿已在另一台设备上发送或删除。再次发送即可作为新邮件发送。
compose-sent-elsewhere = 此邮件已从另一台设备发送。继续撰写即可将你的更改存储为新草稿。
compose-forwarded-gone = 所转发的邮件已不在服务器上，因此其附件已被移除。你可以不带附件发送，或从该邮件现在所在的位置重新转发。

# The editor (a web page inside the composer).
compose-editor-source-placeholder = 粘贴或编写签名的 HTML
compose-editor-signature-tip = 选取签名
compose-editor-quote-remove = 移除引用
compose-editor-signature-add = 添加签名
compose-editor-signature-edited = 已编辑
compose-editor-quote-tip = 显示引用的邮件
compose-editor-label = 邮件
compose-editor-link-placeholder = 粘贴或输入链接，然后按回车键
compose-smime-sign = 用你的证书签名
compose-smime-signed = 已用你的证书签名
compose-smime-encrypt = 加密
compose-smime-encrypted = 已为收件人加密
compose-smime-no-certificate = 这封邮件要求签名或加密，但这个账户在这台{ -device }上没有证书。请关闭这两项，或在设置中导入证书。
compose-smime-missing =
    { $count ->
       *[other] 无法为 { $addresses } 加密：还没有对应的证书。收到来自每个地址的签名邮件后，即可获得证书。
    }
compose-openpgp-sign = 用你的 OpenPGP 密钥签名
compose-openpgp-signed = 已用你的 OpenPGP 密钥签名
compose-openpgp-attach-key = 附上我的公钥
compose-openpgp-key-attached = 已附上你的公钥
compose-openpgp-key-not-attached = 无法附上你的公钥。
compose-openpgp-no-key = 这封邮件要求签名或加密，但这个账户在这台{ -device }上没有 OpenPGP 密钥。请关闭这两项，或在设置中添加密钥。
compose-openpgp-missing =
    { $count ->
       *[other] 无法为 { $addresses } 加密：还没有对应的 OpenPGP 密钥。
    }
compose-openpgp-find =
    { $count ->
       *[other] 查找密钥
    }
compose-openpgp-finding =
    { $count ->
       *[other] 正在查找密钥…
    }
compose-openpgp-none-on-domain =
    { $count ->
       *[other] 对方的域名没有发布密钥。你可以搜索 keys.openpgp.org，但它会因此得知你查找的是谁的密钥。
    }
compose-openpgp-none-on-server =
    { $count ->
       *[other] keys.openpgp.org 上也没有对应的密钥。请让对方把密钥发给你，或关闭加密。
    }
compose-openpgp-search-server = 搜索 keys.openpgp.org
compose-openpgp-search-failed = 搜索失败：{ $error }
compose-openpgp-found = 已找到密钥。现在可以加密发送了。
compose-format-undo = 撤销
compose-format-redo = 重做
compose-format-font = 字体
compose-format-size = 字号
compose-format-strikethrough = 删除线
compose-format-color = 文字颜色
compose-format-align = 对齐
compose-format-outdent = 减少缩进
compose-format-indent = 增加缩进
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = 等宽
compose-font-wide = 加宽
compose-font-narrow = 窄体
compose-size-small = 小
compose-size-normal = 正常
compose-size-large = 大
compose-size-huge = 特大
compose-color-background = 背景颜色
compose-color-text = 文字颜色
compose-color-default = 默认颜色
compose-align-left = 左对齐
compose-align-center = 居中
compose-align-right = 右对齐
compose-editor-link-go = 前往链接：
compose-editor-link-change = 更改
compose-editor-link-remove = 移除
compose-image-small = 小
compose-image-fit = 最佳大小
compose-image-original = 原始大小
compose-image-full = 全宽
compose-image-beside = 文字旁边
compose-image-inline = 文字中
compose-image-alt = 替代文字
compose-image-alt-edit = 编辑替代文字
compose-image-alt-placeholder = 为看不到图片的人描述这张图片
compose-image-remove = 移除
compose-forgot-attachment = 你写了“{ $word }”，但没有附件。要添加文件吗？
compose-forgot-subject = 这封邮件没有主题。
compose-add-subject = 添加主题
compose-send-anyway = 仍然发送
compose-attachment-words = 附件, 附上, 见附件, 已附上
compose-answer-reply = 回复
compose-answer-reply-all = 全部回复
compose-answer-forward = 转发
compose-answer-tip = 回复、全部回复或转发

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = 邮件
compose-toolbar-a11y = 格式
compose-remove-recipient-a11y = 移除 { $address }
compose-attachments-a11y = 附件
compose-suggestions-a11y = 建议
compose-signature-a11y = 签名
compose-quoted-a11y = 引用的邮件
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }，{ $address }，{ $position } / { $count }
compose-suggestion-address-a11y = { $address }，{ $position } / { $count }

compose-editor-quote-failed = 无法预览。引用内容仍会发送。

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = 模板
compose-templates-search = 搜索模板
compose-templates-none = 没有已保存的模板
compose-templates-none-yet = 还没有模板。请在“设置 › 撰写”中用“新建模板”创建，或在写邮件时选择“存为模板”。
compose-templates-save = 存为模板…
compose-templates-manage = 管理模板…
compose-templates-save-title = 存为模板
compose-templates-save-detail = 保存主题和正文。不包括收件人、附件、签名和引用的文字。
compose-templates-name = 模板名称
# The name a template gets when none is typed.
compose-templates-untitled = 未命名
compose-templates-replace = 替换
compose-templates-do-save = 保存
compose-templates-replaces = 已有同名模板。要替换吗？
# Under the name field until a name already used is typed.
compose-templates-replace-how = 要替换现有模板，请输入它的名称。
compose-templates-saved = 已存为模板“{ $name }”
compose-templates-empty = 请先在正文中写点内容，再存为模板。
compose-templates-too-large = 内容太大，无法存为模板。请删掉一张图片后重试。
compose-templates-full = 最多可有 { $n } 个模板。请在“设置 › 撰写”中删除一个。
compose-templates-no-room = 模板已没有可用空间。请在“设置 › 撰写”中删除一个。
compose-templates-taken = 已有同名的模板。
scam-reply-note = 此邮件由 { $name } <{ $address }> 发送，但回复会发送到 { $reply }，你从未给这个地址写过邮件。
scam-reply-warned = 你正在回复的邮件可能是诈骗。你的回复不会发送到 { $address }，而会发送到 { $reply }，你从未给这个地址写过邮件。
scam-reply-instead = 改为回复 { $address }
