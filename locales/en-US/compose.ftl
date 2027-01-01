# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = New message
compose-reply = Reply
compose-pill-draft = Draft

# Fields
compose-from = From
compose-from-tip = Send from another address
compose-add-account = Add account
compose-to = To
compose-cc = Cc
compose-bcc = Bcc
compose-subject = Subject
compose-body-placeholder = Write your message…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Cc Bcc
compose-add-cc-bcc = Add Cc and Bcc
compose-hide-cc-bcc = Hide Cc and Bcc
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Show address fields
compose-hide-addresses = Hide address fields
compose-moving-attachments = Moving the attachments…

# The formatting toolbar (tooltips).
compose-format-bold = Bold
compose-format-italic = Italic
compose-format-underline = Underline
compose-format-link = Link
compose-format-bullets = Bulleted list
compose-format-numbers = Numbered list
compose-format-quote = Quote
compose-format-clear = Clear formatting
compose-format-undo = Undo
compose-format-redo = Redo
compose-format-font = Font
compose-format-size = Size
compose-format-strikethrough = Strikethrough
compose-format-color = Text color
compose-format-align = Align
compose-format-outdent = Decrease indent
compose-format-indent = Increase indent
# The toolbar's menus: fonts (the names of real fonts stay as they are), sizes, colours
# and alignment.
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Fixed width
compose-font-wide = Wide
compose-font-narrow = Narrow
compose-size-small = Small
compose-size-normal = Normal
compose-size-large = Large
compose-size-huge = Huge
compose-color-background = Background color
compose-color-text = Text color
# The button that takes the chosen colour off (its tooltip): the message's own.
compose-color-default = Default color
compose-align-left = Align left
compose-align-center = Center
compose-align-right = Align right

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Pop out
compose-dock = Under the conversation
compose-open-window = Open in its own window
compose-close = Close
compose-back-into-window = Back into the window

# Attachments
compose-attach = Attach
compose-attach-files = Attach files
compose-preview-file = Preview
compose-remove-file = Remove
compose-files-fold = Show one line
compose-files-unfold = Show every attachment
compose-no-folders = Folders can’t be attached. Zip them first.
compose-too-large = Attachments can be 25 MB in total.
compose-paste-picture-failed = That picture couldn’t be pasted.
compose-paste-file-failed = A copied file couldn’t be read.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Sending…
compose-status-saving = Saving…
compose-status-saved = Saved to Drafts
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Saved locally
compose-status-sample = Sample mode: nothing is sent.
# The account it would be sent from is signed out.
compose-status-signed-out = Sign in again to send.
compose-status-drop = Drop files here to attach them.
compose-discard-draft = Discard draft
compose-send-later = Send later
compose-send-later-tip = Sent from this { -device } while Nimbra is running
compose-send = Send

# Asked when a composer with something written is closed.
compose-save-title = Save this draft?
compose-save-detail = Keep it in Drafts to finish later, or discard what you wrote.
compose-discard = Discard
compose-cancel = Cancel
compose-save-draft = Save draft

# Notices and errors
compose-draft-discarded = Draft discarded
# A message being written was put away, saved to Drafts, for another one that opened in its place.
compose-draft-saved = Draft saved
compose-desk-busy = Finish the message in that window first, then put this one back.
compose-not-connected = That account is not connected yet. Try again in a moment.
compose-sample-mode-drafts = Sample mode: drafts are not saved.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = The draft was not saved: { $error }
compose-not-deleted = The draft was not deleted: { $error }
compose-from-not-changed = From was not changed: the attachments could not be read ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = “{ $subject }” needs attention: { $error }
compose-still-saving = That draft is still saving. Try again in a moment.
compose-draft-deleted-elsewhere = This draft was deleted from another device. Keep writing to save it as a new draft.
compose-draft-gone-on-send = Not sent: this draft was sent or deleted from another device. Send again to send it as a new message.
compose-sent-elsewhere = This message was already sent from another device. Keep writing to save your changes as a new draft.
# A forward was not saved or sent: the message it forwards was moved or deleted on the server,
# so the attachments read from it were taken off.
compose-forwarded-gone = The forwarded message is no longer on the server, so its attachments were removed. Send your message without them, or forward that message again from where it is now.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Paste or write the signature's HTML
compose-editor-signature-tip = Choose a signature
compose-editor-quote-remove = Remove quote
compose-editor-signature-add = Add signature
compose-editor-signature-edited = Edited
compose-editor-quote-tip = Show the quoted message
compose-editor-label = Message
compose-editor-link-placeholder = Paste or type a link, then press Return
compose-smime-sign = Sign with your certificate
compose-smime-signed = Signed with your certificate
compose-smime-encrypt = Encrypt
compose-smime-encrypted = Encrypted for its recipients
compose-smime-no-certificate = This message asks to be signed or encrypted, but this account has no certificate on this { -device }. Turn both off, or import the certificate in Settings.
compose-smime-missing =
    { $count ->
        [one] Can’t encrypt for { $addresses }: there is no certificate for them yet. A signed message from them brings one.
       *[other] Can’t encrypt for { $addresses }: there are no certificates for them yet. A signed message from each brings one.
    }
compose-openpgp-sign = Sign with your OpenPGP key
compose-openpgp-signed = Signed with your OpenPGP key
compose-openpgp-attach-key = Attach my public key
compose-openpgp-key-attached = Your public key is attached
compose-openpgp-key-not-attached = Your public key couldn’t be attached.
compose-openpgp-no-key = This message asks to be signed or encrypted, but this account has no OpenPGP key on this { -device }. Turn both off, or add a key in Settings.
compose-openpgp-missing =
    { $count ->
        [one] Can’t encrypt for { $addresses }: there is no OpenPGP key for them yet.
       *[other] Can’t encrypt for { $addresses }: there are no OpenPGP keys for them yet.
    }
compose-openpgp-find =
    { $count ->
        [one] Find key
       *[other] Find keys
    }
compose-openpgp-finding =
    { $count ->
        [one] Looking for the key…
       *[other] Looking for the keys…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] Their own domain doesn’t publish a key. You can search keys.openpgp.org, which then learns whose key you looked for.
       *[other] Their own domains don’t publish keys. You can search keys.openpgp.org, which then learns whose keys you looked for.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] keys.openpgp.org has no key for them either. Ask them to send you their key, or turn off Encrypt.
       *[other] keys.openpgp.org has no keys for them either. Ask them to send you their keys, or turn off Encrypt.
    }
compose-openpgp-search-server = Search keys.openpgp.org
compose-openpgp-search-failed = The search didn’t work: { $error }
compose-openpgp-found = Found the keys. You can send it encrypted now.
# Under a link the cursor is in: where it goes (the address follows), and its buttons.
compose-editor-link-go = Go to link:
compose-editor-link-change = Change
compose-editor-link-remove = Remove
# Under a picture in the message, once it is clicked or just put in: its sizes (Small,
# Best fit for the message's width, its own size, the message's full width), in a
# signature whether it stands beside the text after it or in line with it, its
# description for people who can't see it (the file's name until it is edited), and
# taking it out.
compose-image-small = Small
compose-image-fit = Best fit
compose-image-original = Original size
compose-image-full = Full width
compose-image-beside = Beside text
compose-image-inline = Inline
compose-image-alt = Alt text
compose-image-alt-edit = Edit alt text
compose-image-alt-placeholder = Describe the picture for people who can’t see it
compose-image-remove = Remove

# The reminder when Send finds an attachment mentioned and nothing attached.
# { $word } is the word it found, as written in the list below.
compose-forgot-attachment = You wrote “{ $word }”, but nothing is attached. Did you mean to attach files?
compose-forgot-subject = This message has no subject.
compose-add-subject = Add a subject
compose-send-anyway = Send anyway
# Words and phrases that say a file comes with the message, separated by commas, matched
# as whole words in any case. Keep it short and sure: a word that often means something
# else asks for nothing. End a word with * to match it as a stem (anhäng* for angehängt is
# not a stem: write the forms people use). English is always checked too.
compose-attachment-words = attached, attachment, attachments, attach, see attached, I've attached, included the file
# The composer's switch on a reply or forward: the sender alone, everyone on the message, or
# the message passed on to someone new.
compose-answer-reply = Reply
compose-answer-reply-all = Reply all
compose-answer-forward = Forward
compose-answer-tip = Reply, reply all or forward

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = Message
compose-toolbar-a11y = Formatting
compose-remove-recipient-a11y = Remove { $address }
compose-attachments-a11y = Attachments
compose-suggestions-a11y = Suggestions
compose-signature-a11y = Signature
compose-quoted-a11y = Quoted message
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } of { $count }
compose-suggestion-address-a11y = { $address }, { $position } of { $count }

compose-editor-quote-failed = Preview unavailable. Quote will be sent.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Templates
compose-templates-search = Search templates
compose-templates-none = No saved templates
# Said when T (Reply with a template) is pressed with none saved.
compose-templates-none-yet = No templates yet. Make one with “New template” in Settings › Composing, or with “Save as template” while you write a message.
compose-templates-save = Save as template…
compose-templates-manage = Manage templates…
compose-templates-save-title = Save as template
compose-templates-save-detail = Saves your subject and message. Recipients, attachments, your signature and quoted text aren’t included.
compose-templates-name = Template name
# The name a template gets when none is typed.
compose-templates-untitled = Untitled
compose-templates-replace = Replace
compose-templates-do-save = Save
compose-templates-replaces = A template with this name already exists. Replace it?
# Under the name field until a name already used is typed.
compose-templates-replace-how = To replace an existing template, enter its name.
compose-templates-saved = Saved as template “{ $name }”
compose-templates-empty = Write something in the message to save it as a template.
compose-templates-too-large = Too large for a template. Take out a picture and try again.
compose-templates-full = You can have { $n } templates. Delete one in Settings › Composing.
# All the templates together are as large as they may be.
compose-templates-no-room = Your templates have no room left. Delete one in Settings › Composing.
compose-templates-taken = Another template has this name.
scam-reply-note = This message was sent from { $name } <{ $address }>, but replies go to { $reply }, an address you've never written to.
# In place of `scam-reply-note`, when the message answered has a red scam warning.
scam-reply-warned = The email you're replying to may be a scam. Your reply would go to { $reply }, an address you've never written to, not to { $address }.
scam-reply-instead = Reply to { $address } instead
