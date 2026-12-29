# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = 新規スペース
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = ホーム
spaces-home-a11y = ホーム、すべてのアカウント
spaces-hide-switcher = スペースの切り替えを非表示
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = プライベート
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = スペース{ $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] アカウントなし
       *[other] { $n }個のアカウント
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = 仕事
spaces-sample-side = サイドプロジェクト
palette-deliver-sample = サンプルメールを配信

## New Space and Edit Space

spaces-new-title = 新規スペース
spaces-edit-title = スペースを編集
spaces-name-placeholder = 名前
spaces-icon = アイコン
spaces-color = カラー
spaces-accounts = アカウント
spaces-accounts-note = チェックしたアカウントは、今のスペースからここへ移動します。
spaces-create = 作成
spaces-save = 保存

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = { $name }を自分のスペースに。
spaces-empty-list = このスペースにはまだアカウントがありません。
spaces-empty-sidebar = まだアカウントがありません
spaces-empty-line = スペースには、ほかのスペースとは別に、専用の受信ボックス、検索、差出人メニューがあります。アカウントを追加するか、ここに移動してください。
spaces-empty-add = アカウントを追加
spaces-empty-move-heading = またはここに移動
spaces-empty-move = ここに移動
spaces-empty-move-a11y = { $address }を{ $space }に移動
spaces-empty-show-all = すべて表示（{ $n }）
spaces-empty-keys = { $first }〜{ $last }でスペースを切り替え

## A Space's right-click menu

spaces-menu-rename = 名前を変更…
spaces-menu-icon = アイコン
spaces-menu-color = カラー
spaces-menu-mute = 通知をミュート
spaces-menu-unmute = 通知のミュートを解除
spaces-menu-badge-hide = バッジから除外
spaces-menu-badge-show = バッジに表示
spaces-menu-delete = スペースを削除…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
       *[other] { $name }、未読{ $n }件
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
       *[other] { $name }、未読{ $n }件、ミュート中
    }
# The handle a row is dragged by.
spaces-reorder = 並べ替え
spaces-color-none = カラーなし
spaces-color-red = レッド
spaces-color-orange = オレンジ
spaces-color-yellow = イエロー
spaces-color-green = グリーン
spaces-color-mint = ミント
spaces-color-teal = ティール
spaces-color-blue = ブルー
spaces-color-purple = パープル
spaces-color-pink = ピンク
spaces-color-gray = グレイ
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = 文字
spaces-icon-house = 家
spaces-icon-briefcase = ブリーフケース
spaces-icon-user = 人物
spaces-icon-users = 人々
spaces-icon-heart = ハート
spaces-icon-star = 星
spaces-icon-rocket = ロケット
spaces-icon-code = コード
spaces-icon-book-open = 本
spaces-icon-sparkles = きらめき
spaces-icon-layers = レイヤー
spaces-icon-zap = 稲妻
spaces-icon-mail = メール
spaces-icon-palette = パレット

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = 「{ $name }」を削除しますか？
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = アカウントは「{ $first }」に移動します。メールは削除されません。
spaces-delete-confirm = スペースを削除

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = スペース「{ $name }」へ移動
shortcuts-action-next-space = 次のスペース
shortcuts-action-prev-space = 前のスペース
shortcuts-fixed-go-space = スペースへ移動

## Settings › Spaces

settings-tab-spaces = スペース
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = 仕事とプライベートを分けられます。スペースでアカウントをまとめ、サイドバーには一度に1つのスペースが表示されます。
settings-spaces-point-inbox = 専用の受信ボックス
settings-spaces-point-inbox-detail = サイドバー、すべての受信ボックス、検索、差出人メニューには、そのスペースのアカウントだけが表示されます。
settings-spaces-point-switch = すばやく切り替え
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = サイドバーの下部、{ $first }〜{ $last }、または2本指のスワイプで切り替えます。
settings-spaces-point-mute = ミュート中は静かに
settings-spaces-point-mute-detail = ミュート中のスペースは通知を送らず、バッジも表示しません。グレイの点だけが表示されます。
# Beside New Space.
settings-spaces-new-note = 作成するときにアカウントを選びます。ほかのアカウントはそのままです。
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = スペースごとに専用の受信ボックス、検索、差出人メニューがあります。サイドバーの下部、{ $first }〜{ $last }、または2本指のスワイプで切り替えます。
settings-spaces-switcher = スペースの切り替えを表示
settings-spaces-switcher-detail = スペースを作成する前から、サイドバーの下部に表示されます。
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = スペースが1つ以上あるときは常に表示されます。オフにすると、スペースがない間は表示されません。
settings-spaces-count =
    { $n ->
        [0] アカウントなし
       *[other] { $n }個のアカウント
    }
settings-spaces-muted = ミュート中
settings-spaces-off-badge = バッジに含めない
settings-spaces-empty = ここにアカウントをドラッグ

## An account's page in Settings › Accounts

settings-account-space = スペース
settings-account-space-detail = このスペースを開いているときだけメールが表示されます。
