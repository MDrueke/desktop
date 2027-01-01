# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = 完成
reading-delete = 删除
reading-mark-done = 标记为完成
reading-snooze = 延后
reading-star = 加星标
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = 已读
reading-word-unread = 未读
reading-word-move = 移动
reading-remove-star = 移除星标
reading-labels = 标签
reading-tags = 标记
reading-move-to = 移到
reading-move-to-trash = 移到废纸篓
# In Drafts, the trash button deletes the draft.
reading-discard-draft = 丢弃草稿
reading-more-actions = 更多操作
reading-back-to-list = 返回列表
reading-toggle-list = 显示或隐藏邮件列表
reading-edit-draft = 编辑草稿
reading-edit-draft-tip = 在编辑器中打开此草稿
reading-previous-thread = 上一个对话
reading-next-thread = 下一个对话

# The bar that finds words in the open conversation.
reading-find-placeholder = 在此对话中查找
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } / { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } / { $total }+
reading-find-none = 无匹配项
reading-find-previous = 上一个匹配项
reading-find-next = 下一个匹配项
reading-find-close = 关闭
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = 显示折叠文本中的匹配项

## A message's header

reading-reply-to-message = 回复此邮件
reading-reply-all-to-message = 全部回复此邮件
reading-forward-message = 转发此邮件
reading-text-size = 文字大小
reading-message-actions = 此邮件的更多操作
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = 直到 { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = 发给 { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = 发给 { $first }、{ $second } 和另外 { $n } 人
reading-to-you = 发给你
reading-to-undisclosed = 发给未公开的收件人
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = 我
# The sender, when it is one of the user's own addresses without a name.
reading-me = 我

## The details card under a message's header

reading-field-from = 发件人
reading-field-to = 收件人
reading-field-cc = 抄送
reading-field-reply-to = 回复至
reading-field-date = 日期
# The header as text, copied by "Copy all": one line each.
reading-copied-from = 发件人：{ $value }
reading-copied-to = 收件人：{ $value }
reading-copied-cc = 抄送：{ $value }
reading-copied-reply-to = 回复至：{ $value }
reading-copied-date = 日期：{ $value }
# A pill beside the user's own address.
reading-you = 你
reading-copied = 已拷贝
reading-copy-all = 全部拷贝
reading-copy-address = 拷贝地址
reading-copy-date = 拷贝日期
reading-code = 验证码
reading-copy-code = 拷贝验证码

## Attachments

reading-quick-look = 快速查看
reading-show-in-folder = 在文件夹中显示
reading-add-to-calendar = 添加到日历
reading-event-all-day = 全天
reading-event-range = { $start } – { $end }
reading-event-cancelled = 已取消
reading-event-join = 加入
reading-event-copy-phone = 复制号码
reading-saved = 已存储
reading-save-ask = 存储…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = 已存储到“{ $folder }”
reading-save-to = 存储到“{ $folder }”
reading-save-all = 全部保存
reading-save-picked = 保存 { $n } 个
reading-files-dragged = { $n ->
   *[other] { $n } 个文件
}
reading-save-all-to = 全部保存到“{ $folder }”
reading-drag-not-ready = { $name } 仍在下载。请稍后再拖出来。
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = 文件
reading-attachments-need-account = 附件需要已连接的账户。
reading-preview-failed = 无法预览文件：{ $error }
reading-save-failed = 无法存储附件：{ $error }
reading-ask-save-failed = 无法询问存储位置：{ $error }
reading-download-failed = 无法获取附件：{ $error }
reading-image-failed = 无法获取图片：{ $error }
reading-open-not-what-it-says = 此附件的内容与其名称不符，因此未打开。
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = “{ $folder }”不存在，因此已存储到“下载”。

## The thread

reading-remove-label = 移除标签
reading-remove-tag = 移除标记
reading-in-trash-own-server = 在废纸篓中。你的邮件服务器可能会在一段时间后将其删除。
reading-in-trash-gmail = 在废纸篓中。Gmail 会在 30 天后将其永久删除。
reading-restore = 恢复
reading-in-spam = 此邮件在垃圾邮件中。请小心其中的链接和附件。
reading-not-spam = 不是垃圾邮件
reading-unsubscribe = 退订
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = 在浏览器中打开 { $host } 以退订
reading-unsubscribe-opens-page = 在浏览器中打开该列表的页面以退订
reading-unsubscribe-prepares = 准备一封退订邮件供你发送
reading-unsubscribe-invalid = 此列表的退订地址无效。
reading-unsubscribe-busy = 请完成或关闭你正在撰写的内容，然后再次点按“退订”。
reading-unsubscribe-asks = 请求 { $host } 为你退订，无需打开其页面
reading-unsubscribed = 已退订
reading-unsubscribe-sent = 已请求 { $host } 为你退订。
reading-unsubscribe-refused = { $host } 未接受请求。再次点按“退订”可打开其页面。
reading-expand-all = 全部展开
reading-collapse-all = 全部折叠
# The button on a reply's quoted history.
reading-quoted-show = 显示已隐藏的内容
reading-quoted-hide = 隐藏已展开的内容
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
       *[other] { $n } 封邮件不在废纸篓中
    }
reading-aside-not-in-spam =
    { $n ->
       *[other] { $n } 封邮件不在垃圾邮件中
    }
reading-aside-deleted =
    { $n ->
       *[other] { $n } 封已删除的邮件
    }
reading-aside-in-spam =
    { $n ->
       *[other] { $n } 封邮件在垃圾邮件中
    }
reading-aside-in-trash-or-spam =
    { $n ->
       *[other] { $n } 封邮件在废纸篓或垃圾邮件中
    }
reading-aside-show = 显示
reading-message-deleted = 已删除
reading-message-in-spam = 在垃圾邮件中
reading-message-draft = 草稿
reading-aside-hide = 隐藏
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
       *[other] { $n } 封隐藏的邮件
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = 来自 { $names }
reading-senders-two = { $a } 和 { $b }
reading-senders-three = { $a }、{ $b } 和 { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
       *[other] { $a }、{ $b } 和另外 { $n } 人
    }

## A message's body

reading-long-message = 此邮件较长，因此未显示其余部分。
reading-show-whole-message = 显示完整邮件
reading-images-hidden = 为保护你的隐私，远程图片已隐藏。
reading-load-images = 载入图片
reading-images-off = 阅读器视图中的图片已隐藏。
reading-show-images = 显示图片
reading-images-shown = 阅读器视图中的图片已显示。
reading-hide-images = 隐藏图片
reading-images-always-from = 始终载入 { $sender }
reading-images-unverified = Nimbra 无法验证此发件人。
reading-images-failed = 此邮件未通过其发件人的验证，因此其图片不会自动加载。
# An image that is not shown, with its description.
reading-image-alt = 图片：{ $alt }
reading-no-content = 无内容
reading-load-failed = 无法载入此邮件。
reading-message-gone = 此邮件已不在服务器上。
reading-show-failed = 无法显示此邮件。
reading-try-again = 重试
# The AI summary over a thread, and how many messages it sums up.
reading-brief = 摘要
reading-brief-from =
    { $n ->
       *[other] 基于 { $n } 封邮件
    }

## Notices

reading-no-html = 此邮件没有可显示的 HTML 版本。
reading-original-unavailable = 此系统不支持原始格式视图。
reading-still-loading = 邮件仍在载入。请稍后再试。

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = { $date } 打印自 Nimbra
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
       *[other] 对话 · { $n } 封邮件
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = 第 { $place } 封邮件，共 { $n } 封
reading-print-message = 邮件
reading-print-no-subject = （无主题）
# Who a printed message went to; { $names } is a list of names.
reading-print-to = 发给 { $names }
reading-print-cc = 抄送 { $names }
reading-print-opened-pdf = 此桌面没有打印对话框，已改为以 PDF 打开。请从那里打印。
reading-print-failed = 无法准备要打印的页面。请稍后再试。

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = 此邮件太大，无法在此显示。

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = 已签名
reading-smime-signed-encrypted = 已签名并加密
reading-smime-unverified = 签名未验证
reading-smime-mismatch = 签名者不匹配
reading-smime-invalid = 签名无效
reading-smime-encrypted = 已加密
reading-smime-locked = 无法解密
reading-smime-trusted-detail = 签名有效，且其证书受信任。邮件自签名后未被更改。
reading-smime-unverified-detail = 签名有效，但其证书来自这台{ -device }不信任的颁发机构。
reading-smime-mismatch-detail = 签名有效，但其证书属于另一个地址，而非发件人的地址。
reading-smime-invalid-detail = 邮件在签名后被更改，或签名已损坏。
reading-smime-encrypted-detail = 这封邮件是为你加密的，并已在这台{ -device }上解密。
reading-smime-locked-detail = 这封邮件是为一个不在这台{ -device }上的证书加密的。请在设置中导入该证书以阅读邮件。
reading-openpgp-unverified = 已签名，密钥未验证
reading-openpgp-trusted-detail = 签名有效，且你已验证这个 OpenPGP 密钥。邮件自签名后未被更改。
reading-openpgp-unverified-detail = 签名有效。要确认密钥属于发件人，请与对方核对其指纹，然后在设置中将其标记为已验证。
reading-openpgp-mismatch-detail = 签名有效，但其 OpenPGP 密钥属于另一个地址，而非发件人的地址。
reading-openpgp-locked-detail = 这封邮件使用 OpenPGP 加密。请在设置中添加你的 OpenPGP 密钥以阅读邮件。
reading-openpgp-changed = { $address } 的 OpenPGP 密钥已更改。在信任它之前，请向对方确认新指纹确实属于对方。
reading-openpgp-changed-before = 之前：{ $fingerprint }
reading-openpgp-changed-now = 现在：{ $fingerprint }
reading-openpgp-attached-key = 这封邮件附有一个 OpenPGP 密钥。添加后，即可给其所有者发送加密邮件。
reading-openpgp-add-key = 添加密钥
reading-openpgp-key-added = 已添加 { $address } 的 OpenPGP 密钥。
reading-openpgp-key-not-added = 无法添加该密钥。

reading-view-eml = 查看源文件
reading-source-title = 邮件源文件
reading-source-tab-full = 完整邮件
reading-source-tab-headers = 邮件头
reading-source-copy-eml = 复制源文件
reading-source-copy-headers = 复制邮件头
reading-source-save-eml = 保存源文件
reading-source-loading = 正在加载源文件…
reading-source-unavailable = 此邮件没有可用的源文件。
reading-source-failed = 无法加载源文件：{ $error }
reading-source-truncated = 为保持流畅，仅显示前 256 KB。请使用“复制源文件”或“保存源文件”获取完整邮件。
reading-source-too-large = 此邮件大于 10 MB，未复制到剪贴板。请改用“保存源文件”。
reading-source-copied = 已复制源文件
reading-source-saved = 已保存 { $name }
notes-add = 添加备注
notes-edit = 编辑备注
notes-placeholder = 给自己写条备注…
notes-save = 保存备注
notes-delete = 删除备注
notes-deleted = 已删除备注


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = 稍后回复
reply-later-remove = 从“稍后回复”中移除
reply-later-added = { $n ->
    [1] 已添加到“稍后回复”
   *[other] 已将 { $n } 个添加到“稍后回复”
}
reply-later-removed = { $n ->
    [1] 已从“稍后回复”中移除
   *[other] 已将 { $n } 个从“稍后回复”中移除
}
# Over the pile's list.
reply-later-count = { $n ->
   *[other] { $n } 个待回复
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = 依次回复
reply-later-skip = 跳过
reply-later-stop = 停止
reply-later-all-answered = 已全部回复
reply-later-empty-title = 没有待回复的对话
reply-later-empty-line = 你放入“稍后回复”的对话会在这里等候。

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = 来自 { $sender } 的邮件，{ $when }
reading-message-draft-a11y = { $sender } 的草稿，{ $when }
reading-attachments-a11y = 附件
reading-more-files = 另外 { $n } 个
reading-more-files-a11y =
    { $n ->
       *[other] 显示另外 { $n } 个附件
    }
reading-labels-a11y = 标签

reading-also-in = 同时位于 { $accounts }

screener-ask = { $name } 首次给你发邮件。要接受其邮件吗？
screener-yes = 接受
screener-no = 阻止
screener-yes-tip = 接受：其邮件今后会进入收件箱
screener-no-tip = 阻止：其邮件今后会进入“已阻止”
screener-let-in = { $name } 现在可以给你发邮件了
screener-offline = 你已离线。阻止发件人需要网络连接。
screener-not-saved = 无法更改此设置。
scam-careful = 请小心这封邮件。
scam-title = 此邮件可能是诈骗
scam-title-company = 此邮件可能并非来自 { $company }
scam-look-alike = 此邮件来自 { $domain }，看起来像 { $like }，但并不是同一个网站。
scam-name-in-domain = 此邮件来自 { $domain }，使用了 { $like } 的名称，但并不是同一个网站。
scam-other-ending = 此邮件来自 { $domain }，而不是 { $like }。
scam-claims-company = 发件人名称是“{ $name }”，但邮件来自 { $domain }。
scam-personal-mailbox = 发件人名称是“{ $name }”，但邮件来自个人邮箱 { $address }。
scam-unreadable-sender = 发件人名称是“{ $name }”，但其地址无法读取。
scam-hosted-page = 有链接指向 { $opens }，任何人都可以在该服务上创建网页。
scam-link-mismatch = 有链接显示为 { $shown }，但实际打开 { $opens }。
scam-link-look-alike = 有链接显示为 { $shown }，但实际打开 { $opens }，后者只是看起来像同一个网站。
scam-opens-look-alike = 有链接打开 { $opens }，该网站被做成类似 { $like } 的样子。
scam-number-link = 有链接打开纯数字地址 { $opens }。
scam-known-name = { $name } 通常使用 { $usual } 发信，而不是 { $address }。
scam-failed-checks = 此邮件声称来自 { $domain }，但未通过可证明这一点的检查。
scam-address-in-name = 发件人名称中显示了不属于其本人的电子邮件地址：{ $name }。
scam-risky-file = 文件 { $name } 可能会损害你的电脑。
scam-replies-elsewhere = 回复会发送到另一个地址 { $address }。
scam-first-from-domain = 你通常不会收到来自 { $domain } 的邮件。
scam-nameless = 此邮件来自 { $domain }，但其中的链接指向 { $opens }，而正文对两者都没有提及。
scam-hidden-text = 此邮件隐藏了大量文字，这是绕过垃圾邮件过滤器的伎俩。
scam-impossible-address = 发件人地址 { $address } 不可能是真实地址。
scam-odd-letters = “{ $text }”中隐藏了不可见或形似的字符。
scam-your-name = 发件人名称显示为你的名字 { $name }，但邮件来自别处。
scam-mailbox-notice = 此邮件与你的邮箱有关，但没有迹象表明它由你的邮件服务商发送。
scam-greets-by-address = 此邮件用你的电子邮件地址而不是名字称呼你。
scam-only-picture = 此邮件只有一张图片，无法证明是谁发送的。
scam-to-spam = 移到垃圾邮件
scam-trust = 信任此发件人
scam-link-title = 此链接会前往别处
scam-link-detail = 文字显示为 { $shown }，但链接打开的是 { $opens }。
scam-link-stay = 不打开
scam-link-open = 仍然打开

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = 与 { $name } 的往来记录
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = 全部显示
reading-person-none = 没有其他对话
reading-person-about = 关于发件人
reading-person-count =
    { $n ->
       *[other] 另外 { $n } 个对话
    }
reading-person-count-over = 另外超过 { $n } 个对话
reading-person-show-in = 始终显示在
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }：{ $text }
