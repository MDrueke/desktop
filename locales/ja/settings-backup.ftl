# Settings › General › Backup

settings-backup = バックアップ
settings-backup-title = 設定をバックアップ
# Shown under the buttons until one is used.
settings-backup-detail = 環境設定、アカウント、署名、テンプレート、フィルタ、アドレス、メモ、ラベルのカラー、カラールール、スマートメールボックス、ショートカット、クイックアクション、スワイプアクションを1つのファイルにまとめます。カラールールとスマートメールボックスには、指定したアドレスと言葉が含まれます。パスワード、サインイン情報、メールは含まれません。ファイルは暗号化されません。
settings-backup-export = 書き出す…

# The settings as a file someone edits by hand.
settings-file-title = 設定ファイル
settings-file-detail = 環境設定とショートカットをJSON形式で保存したファイルです。編集したり、ほかの構成ファイルと一緒に管理したりできます。ファイルでの変更は、Nimbraに戻ると反映されます。アカウントは含まれません。
settings-file-open = ファイルを開く
settings-file-not-an-object = 設定が含まれていません
settings-file-not-read = 設定ファイルを読み込めなかったため、何も変更されませんでした：{ $error }
settings-file-not-made = 設定ファイルを作成できませんでした：{ $error }
settings-file-not-saved = 設定ファイルを保存できなかったため、「設定」での変更はファイルに含まれていません：{ $error }
settings-backup-import = 読み込む…
# The button of the system's Open dialog.
settings-backup-import-prompt = 読み込む
# { $error } is the system's reason, in English.
settings-backup-not-made = バックアップを作成できませんでした：{ $error }
# { $name } is the file's name.
settings-backup-saved = 「{ $name }」として保存しました。安全な場所に保管してください。
settings-backup-saved-without-filters = { $accounts }のフィルタは読み取れなかったため、含まれていません。
settings-backup-not-saved = 「{ $name }」を保存できませんでした：{ $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = 開けませんでした：{ $error }
settings-backup-not-read = 読み込めませんでした：{ $error }
# After importing. { $name } is the file's name.
settings-backup-imported = 「{ $name }」から読み込みました。
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = サイドバーから{ $accounts }にサインインしてください。
settings-backup-imported-templates-skipped = { $n }個のテンプレートを追加できませんでした。
settings-backup-imported-filters-skipped = { $n }個のフィルタを追加できませんでした。
settings-backup-imported-filters-failed = { $accounts }のフィルタを追加できませんでした。
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
       *[other] 「{ $name }」から読み込みました。署名を復元するには、{ $accounts }を追加してから、もう一度読み込んでください。
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest }、{ $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = 、

## The dialog before importing

settings-backup-replace-title = 設定を置き換えますか？
settings-backup-replace = 置き換える
# { $name } is the file's name.
settings-backup-replace-detail = 環境設定、カラールール、スマートメールボックス、ショートカット、クイックアクション、スワイプアクションが「{ $name }」の内容になります。
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = 環境設定、カラールール、スマートメールボックス、ショートカット、クイックアクション、スワイプアクションが「{ $name }」の内容になります。{ $accounts }の署名、アドレス、ラベルのカラーも同様です。
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
       *[other] { $accounts }はこの{ -device }にありません。署名を復元するには、追加してからもう一度読み込んでください。
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = { $accounts }もサインアウトした状態で追加されます。完了したらサインインしてください。
settings-backup-replace-spaces = ファイルの{ $n }個のスペースが、今のスペースに置き換わります。
settings-backup-replace-templates = 今のテンプレートに{ $n }個のテンプレートが追加されます。
settings-backup-replace-filters = 今のフィルタに{ $n }個のフィルタが追加されます。
settings-backup-replace-filters-trash = そのうち{ $n }個はメールをゴミ箱に移動します。
