# Writing help: the user's own model (on this computer, their API key, or their installed
# Claude Code or Codex) summarizing, translating and editing mail. Settings › AI, the
# reader's card, and what went wrong.

## Where requests go

ai-provider-local = 在這部{ -device }上
ai-provider-anthropic = Anthropic API
ai-provider-openai = OpenAI API
ai-provider-gemini = Gemini API
ai-provider-custom = 其他服務
ai-provider-claude-code = Claude Code
ai-provider-codex = Codex
ai-provider-antigravity = Antigravity
# The card's line naming where it ran, before the model: "On this Mac · qwen3.5:9b".
ai-source-local = 在這部{ -device }上

## Settings › AI

settings-tab-ai = AI
settings-ai-on = 寫作輔助
settings-ai-on-detail = 由你選擇的模型進行摘要、翻譯和編輯。Nimbra 沒有自己的伺服器：要求只會傳送到你選擇的地方。
settings-ai-missing-model = 請在下方選擇一個模型。在此之前，寫作輔助不會出現在你的郵件中。
settings-ai-missing-key = 請在下方新增你的 API 金鑰。在此之前，寫作輔助不會出現在你的郵件中。
settings-ai-missing-program = 程式沒有安裝在 Nimbra 尋找的位置。請安裝並登入，或選擇其他提供者。在此之前，寫作輔助不會出現在你的郵件中。
settings-ai-missing-address = 此位址無法使用：需要 https，或指向 localhost 的一般 http。修正之前，寫作輔助不會出現在你的郵件中。
settings-ai-provider = 要求傳送到何處
settings-ai-provider-label = 供應商
settings-ai-stays-local = 留在這部{ -device }上：你的郵件不會傳送到任何地方。
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-sends-to = 會將你詢問的郵件，以及 Nimbra 為回答你的問題而找到的郵件，傳送給 { $provider }，並適用其條款。
settings-ai-voice = 像我一樣寫
settings-ai-voice-detail-local = 向模型展示最多 10 封你傳送過的郵件，讓它寫的內容更像你。這些郵件留在這部{ -device }上。
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-voice-detail = 向模型展示最多 10 封你傳送過的郵件，讓它寫的內容更像你。這些郵件會隨要求傳送給 { $provider }。
settings-ai-address = 位址
settings-ai-address-local-detail = Ollama、LM Studio、llama.cpp 或 Jan 在這部{ -device }上監聽的位址。
settings-ai-address-detail = 該服務相容於 OpenAI 的位址，以 https:// 開頭。
settings-ai-address-invalid = 請使用 https:// 位址，或這部{ -device }上的 http:// 位址。
settings-ai-detecting = 正在尋找 Ollama 和 LM Studio…
# { $runtimes }: the names of what answered, "Ollama, LM Studio".
settings-ai-detected = 正在執行：{ $runtimes }
settings-ai-detected-none = 常用位址上沒有正在執行的服務。
settings-ai-install-hint = 安裝 Ollama 或 LM Studio，然後下載一個模型，例如 qwen3.5:9b 或 gemma4:12b。
settings-ai-key = API 金鑰
settings-ai-key-placeholder = 貼上你的 API 金鑰
settings-ai-key-detail = 保存在{ -secrets }中，不會再次顯示。
settings-ai-key-optional = 僅在服務要求時填寫。保存在{ -secrets }中。
settings-ai-key-saved = 已儲存在{ -secrets }中。
settings-ai-key-elsewhere = 已儲存的金鑰用於 { $address }，不會傳送給此服務。如果此服務要求金鑰，請貼上它的金鑰。
settings-ai-key-save = 儲存
settings-ai-key-forget = 移除
settings-ai-model = 模型
settings-ai-model-default = 預設
settings-ai-model-detail = 此供應商提供給你的模型。
settings-ai-models-loading = 正在載入模型…
settings-ai-models-unavailable = 沒有模型
settings-ai-models-none = 它沒有提供任何模型。
settings-ai-models-none-local = 還沒有模型。請先下載一個，然後重新整理。
settings-ai-models-no-runtime = 沒有正在執行的服務。請啟動 Ollama 或 LM Studio，然後重新整理。
settings-ai-models-no-key = 請先儲存你的 API 金鑰。
settings-ai-models-refused = 金鑰遭到拒絕。
settings-ai-refresh = 重新整理
settings-ai-limit = 回答長度上限
settings-ai-limit-detail = 模型一次回答最多可寫的量，以 token 計，包括它的思考。如果回答沒寫完就停了，請調高。
settings-ai-cli-program = 程式
settings-ai-cli-missing = 找不到。請安裝並登入，然後重新打開這裡。
settings-ai-cli-model-detail = 「預設」是 Claude Code 選擇的模型。其他選項一律是該類型的最新模型。
settings-ai-codex-model-detail = 由 Codex 為你選擇的模型。
settings-ai-claude-code-note = 透過你自己的 Claude Code 執行，使用你的 Claude 方案，並適用 Anthropic 的條款。Nimbra 從不讀取你的登入資訊，也不提供任何工具給它。
settings-ai-codex-note = 透過你自己的 Codex 執行，使用你的 ChatGPT 方案或金鑰，並適用 OpenAI 的條款。Nimbra 從不讀取你的登入資訊，如果它試圖使用工具，Nimbra 會將其停止。
settings-ai-gemini-note = 請在 Google AI Studio 中，從已啟用帳單的 Cloud 專案取得金鑰。在 Google 的免費層級，你傳送的內容可能被用來改善 Google 的產品，並可能由其審查人員閱讀。
settings-ai-antigravity-model-detail = 你的 Antigravity 提供的模型。「預設」是它自己選擇的模型。
settings-ai-antigravity-note = 透過你自己的 Antigravity 執行，使用你的 Google 帳戶或金鑰，並適用 Google 的條款。Nimbra 從不讀取你的登入資訊，如果它試圖使用工具，Nimbra 會將其停止。需要 1.5.1 或更新版本。
settings-ai-try = 試試看
settings-ai-try-detail = 讓它修改一個短句，確認它能回答。
settings-ai-try-button = 試試看
settings-ai-try-running = 正在詢問…
# { $answer }: the model's answer.
settings-ai-try-worked = 可以使用：「{ $answer }」
settings-ai-facts = 運作方式
settings-ai-fact-server = Nimbra 沒有 AI 服務，中間也沒有伺服器：它會用你自己的金鑰或登入資訊，直接與你選擇的供應商溝通。
settings-ai-fact-review = 模型不會傳送、移動或更改任何內容。每個回答都會先給你看，由你決定保留什麼。
settings-ai-fact-tools = 模型只會收到你詢問的文字，或 Nimbra 為回答你的問題而找到的郵件：沒有工具，也沒有檔案。

## The reader's card

ai-card-summary = 摘要
# { $language }: the language's own name, "Deutsch".
ai-card-translation = 翻譯 · { $language }
ai-card-thinking = 正在思考…
# After the model's name, on an answer written like the user's own emails ("Haiku · like 8 of your emails").
ai-card-voice = { $count ->
   *[other] 參考了你的 { $count } 封郵件
}
ai-card-copy = 拷貝
ai-card-again = 再試一次
ai-card-close = 關閉
ai-card-open-settings = 打開設定
# { $provider }: a company ("Anthropic") or a service's address.
ai-card-notice = 這會將對話傳送給 { $provider }，並適用其條款。只會詢問你一次。
ai-card-continue = 繼續
ai-card-cancel = 取消
ai-menu-summarize = 摘要
ai-menu-translate = 翻譯郵件
ai-menu-translate-to = 翻譯為…
ai-language-search = 搜尋語言
# The last row of the list of languages while the search names none of them:
# { $language } is what was typed, used as the language.
ai-menu-translate-typed = 翻譯為「{ $language }」
ai-review-go = 開始

## The composer's writing help: ⌘J's menu and the card above the message

ai-compose-tip = 寫作輔助
ai-menu-write = 撰寫…
ai-menu-tone = 更改語氣…
ai-menu-ask = 修改…
ai-menu-back = 返回
ai-action-write = 撰寫
ai-action-reply = 回覆
ai-action-improve = 潤飾
ai-action-fix-grammar = 修正文法
ai-action-shorten = 縮短
ai-action-expand = 擴寫
ai-action-ask = 修改
ai-tone-friendlier = 更友善
ai-tone-more-formal = 更正式
ai-tone-more-direct = 更直接
ai-tone-more-confident = 更有自信
ai-card-title = 寫作輔助
ai-ask-write = 要寫些什麼？
ai-ask-ask = 要改些什麼？
# { $provider }: a company ("Anthropic") or a service's address.
ai-review-notice = 這會將你寫的內容以及你回覆的對話傳送給 { $provider }，並適用其條款。只會詢問你一次。
# The same, with Settings › AI › Write like me on.
ai-review-notice-voice = 這會將你寫的內容、你回覆的對話，以及最多 10 封你以前傳送的郵件（作為你寫作方式的範例）傳送給 { $provider }，並適用其條款。只會詢問你一次。
ai-review-nothing = 請先寫點內容，或選取要修改的文字。
ai-review-replace = 取代
ai-review-insert = 插入
ai-review-apply-tip = 放入郵件
ai-review-stop = 停止
ai-review-discard = 捨棄

## Fix grammar, in the message itself: the bar over it, and each correction's own box

ai-fix-word = 一處更正
ai-fix-working = 正在更正…
ai-fix-previous = 上一處更正
ai-fix-next = 下一處更正
ai-fix-original = 原文
ai-fix-reject = 拒絕
ai-fix-accept = 接受
ai-fix-accepted = 已接受更正
ai-fix-rejected = 已還原原文
ai-fix-none = 未發現錯誤
ai-fix-put-back = 還原
ai-fix-correct = 更正
ai-fix-count = { $count } 處更正

# The same, once writing help changed the message any other way (shorter, as asked, translated)
ai-edit-word = 一處修改
ai-edit-previous = 上一處修改
ai-edit-next = 下一處修改
ai-edit-accepted = 已接受修改
ai-edit-none = 沒有需要修改的地方
ai-edit-count = { $count } 處修改

## What went wrong (`AiError`)

ai-error-not-set-up = 寫作輔助尚未設定：請在「設定 › AI」中選擇供應商和模型。
ai-error-bad-endpoint = 無法使用這個位址。請使用 https://，只有這部{ -device }上的位址才能使用 http://。
ai-error-unreachable = 沒有回應。模型是否正在執行？你是否已連上網路？
ai-error-unauthorized = 金鑰或登入遭到拒絕。
ai-error-rate-limited = 供應商忙碌中，或已達到你方案的上限。請稍後再試。
ai-error-no-such-model = 無法使用這個模型。請在「設定 › AI」中選擇其他模型。
ai-error-too-long = 內容太長，這個模型無法處理。
ai-error-provider = 供應商這次無法回答。
ai-error-bad-answer = 無法讀取回答。
ai-error-cli-missing = 這個程式沒有安裝在 Nimbra 尋找的位置。
ai-error-cli-signed-out = 尚未登入。請先在終端機中打開它並登入。
ai-error-tool-refused = 它試圖使用工具，因此 Nimbra 已將其停止。
ai-error-cli-outdated = 這個版本對 Nimbra 來說太舊了。請更新後再試一次。
ai-error-cli-extras = 它設定了掛鉤或 MCP 伺服器，可能在 Nimbra 能停止它們之前就執行。請移除它們，或選擇其他供應商。
ai-error-timed-out = 未能及時回答。
ai-error-cancelled = 已停止。

## An answer stopped at the limit (Settings › AI) before it was finished

# { $limit }: the limit in tokens, its thousands grouped ("10,000"); always a round number of thousands.
ai-limit-reached = 回答達到了 { $limit } token 的上限，沒寫完就停了。
ai-limit-change = 變更上限

## The panel beside the mail (ask_panel.rs)

ask-title = 提問
ask-placeholder = 要找的郵件，或一個問題…
# The field once something was asked: a correction ("no, the whole year") or another question.
ask-placeholder-next = 補充說明，或問點別的…
# Over questions about the email that is open. { $subject }: its subject.
ask-about-open = 關於「{ $subject }」
# Over questions about every email.
ask-about-all = 在所有郵件中
ask-new = 新對話
ask-send = 提問
ask-stopped = 已停止。
ask-suggest-find = 找出上個月的發票
ask-suggest-week = 這週收到了什麼重要郵件？
ask-suggest-todo = 我需要做什麼？
ask-suggest-reply = 草擬一封回覆
ask-needs-model = 請在「設定 › AI」中選擇負責回答的模型。
# { $provider }: a company ("Anthropic") or a service's address.
ask-notice = 你的問題會傳送給 { $provider }，並受其條款約束。如果需要閱讀郵件才能回答，這些郵件也會一併傳送。這個提示只會出現一次。
ask-replying = 回覆已開啟。建議的文字會寫在其中：傳送前請先讀一遍。
ask-reply-busy = 請先寫完或關閉你正在寫的郵件。
# The model's answer could not be used.
ask-unclear = 模型沒有理解。請再試一次，或換個說法。
ask-looking = 正在搜尋…
ask-found = { $n ->
   *[other] 找到 { $count } 封郵件，已顯示在列表中。
}
ask-found-about = 找到約 { $count } 封郵件，已顯示在列表中。
ask-found-none = 找不到郵件。
ask-wider-dates = 搜尋所有日期
ask-wider-words = 不含這些字詞搜尋
ask-read = { $count ->
    [0] AI 沒有閱讀任何郵件
   *[other] AI 閱讀了 { $count } 封郵件
}
# When not all that was found was read. { $found }: how many were found.
ask-read-of = AI 閱讀了 { $count } 封郵件，共找到 { $found } 封
# { $found }: how many were counted, and there are more.
ask-read-of-more = AI 閱讀了 { $count } 封郵件，共找到超過 { $found } 封
# A button: has the AI read { $count } more of the emails found, and answer again.
ask-read-more = 再閱讀 { $count } 封
# A button: opens a reply to { $name }, who wrote the email the answer comes from.
ask-reply-to = 回覆 { $name }
# { $provider }: the company whose model was asked, such as Anthropic.
ask-sealed = { $count ->
   *[other] 找到的郵件中有 { $count } 封已加密，未傳送給 { $provider }。回答可能不完整。
}
# { $what }: what was looked for, as the ask-with- messages say it: "from Orange, “invoice”".
ask-step-searched = 搜尋：{ $what }
ask-step-read = 正在閱讀「{ $subject }」
ask-with-word = 「{ $word }」
ask-with-from = 來自 { $who }
ask-with-to = 寄給 { $who }
ask-with-person = 與 { $who } 往來
ask-with-subject = 主旨「{ $word }」
ask-with-attachment = 有附件
ask-with-since = { $day } 起
ask-with-before = { $day } 之前
ask-with-not = 排除 { $what }
ask-with-or = 或
