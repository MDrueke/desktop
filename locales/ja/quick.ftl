## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }：{ $n ->
       *[other] { $n }件の会話
    }
# Everything was as the action would set it.
quick-nothing = { $name }：変更するものはありません。
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
       *[other] { $n }件はそのままです：{ $why }。
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
       *[other] { $accounts }にフォルダ「{ $folder }」がありません
    }
quick-no-tag =
    { $count ->
       *[other] { $accounts }にラベル「{ $tag }」がありません
    }
quick-not-connected =
    { $count ->
       *[other] { $accounts }が接続されていません
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
       *[other] { $accounts }のフォルダがまだ読み込まれていません（一度開いてください）
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = 下書き、迷惑メール、またはゴミ箱にあります
# Reminders are kept with the mail on this computer.
quick-no-reminders = この{ -device }に保存されたメールを開けないため、受信ボックスに戻せません
# Several account names.
quick-two = { $one }と{ $two }
quick-more = { $one }、{ $two }、ほか{ $n }件

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = 新規
quick-edit = 編集
quick-delete = 削除
quick-delete-question = 「{ $name }」を削除しますか？
# The page's title.
quick-title-new = 新規クイックアクション
quick-title-edit = クイックアクションを編集
quick-name = 名前
# An example of a name.
quick-name-placeholder = ニュースレター
quick-key = キー
quick-key-detail = 開いている会話、または選択した会話に適用されます。
quick-key-clear = キーを外す
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key }は現在{ $names }で使われています。保存すると、このアクションに割り当てられます。
# The heading over the steps below.
quick-steps = ステップ
quick-step-read = 既読または未読
quick-step-star = スター
quick-step-add-tags = ラベルを追加
quick-step-remove-tags = ラベルを外す
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = リマインド
quick-no-reminder = リマインドなし
quick-remind-detail = 受信ボックスから外れ、その時刻に戻ってきます。
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = スヌーズ：{ $when }
# Where the conversation goes, after the other steps.
quick-step-then = そのあと
# A step's options; the first leaves the conversation as it is.
quick-as-is = 変更しない
quick-mark-read = 既読にする
quick-mark-unread = 未読にする
quick-star-on = スターを付ける
quick-star-off = スターを外す
quick-choose-tag = ラベルを選択…
quick-no-tags = ラベルはまだありません
quick-all-tags = ほかのラベルはありません
# The ✕ on a tag in the list.
quick-tag-off = 「{ $tag }」をリストから外す
quick-then-stay = そのまま残す
quick-then-archive = アーカイブ
quick-then-move = 移動
quick-folder = フォルダ
quick-folder-detail = それぞれの会話のアカウント内で、名前で探します。
quick-choose-folder = フォルダを選択…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = 現在どのアカウントにもありません：{ $names }
quick-save = 保存
quick-needs = 名前と1つ以上のステップが必要です。
# Its steps in a line, under its name.
quick-sum-add = { $tags }を追加
quick-sum-remove = { $tags }を外す
quick-sum-move = { $folder }に移動
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = 続きは設定 › ショートカットで
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = クイックアクションを編集…

quick-step-copy = コピー先
quick-copy-detail = スレッド自体の移動先とは別に、もう 1 つコピーを入れます。
quick-no-copy = コピーしない
quick-sum-copy = { $folder } にコピー
quick-one-folder = { $accounts } ではメールを 1 つのフォルダにしか置けず、コピーすると移動になるため
quick-step-save = 添付ファイルの保存先
quick-save-detail = 最初に保存します。取り消してもファイルは残ります。
quick-save-off = 保存しない
quick-save-gone = 現在このコンピュータにありません: { $folder }
quick-sum-save = 添付ファイルを { $folder } に保存
quick-saving = { $name }: 添付ファイルを保存中…
quick-saved = { $folder } に保存したファイル: { $n }。取り消しても残ります。
quick-saved-before = 添付ファイルはすでに { $folder } にあります。
quick-no-files = 保存する添付ファイルはありません。
quick-saved-only = その間にリストが変わったため、ほかの手順は実行されませんでした。
quick-no-save-folder = フォルダ「{ $folder }」にアクセスできないため
quick-not-saved = 「{ $file }」を保存できなかったため（{ $error }）
quick-not-read = 添付ファイルを読み込めなかったため（{ $error }）
quick-locked = 暗号化されていて、ここでは開けないため
