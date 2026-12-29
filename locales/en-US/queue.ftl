## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Actions
queue-cancel = Cancel
queue-cancel-all = Cancel all
queue-retry = Retry
# How far an action is: conversations with an answer, of all of them.
queue-count = { $done } of { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Starts after { $name }
queue-waiting-online = Waiting to go online
queue-empty = Nothing is waiting to go out.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } of { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n } actions · { $done } of { $total }
# Conversations the server refused to move (they are back where they were, until Retry).
queue-failed-move =
    { $n ->
        [one] { $n } couldn’t move
       *[other] { $n } couldn’t move
    }
queue-failed-change =
    { $n ->
        [one] { $n } couldn’t be changed
       *[other] { $n } couldn’t be changed
    }
# Action names; { $name } is a label or folder.
queue-move-to = Move to “{ $name }”
queue-label = Label “{ $name }”
queue-unlabel = Remove “{ $name }”
# A finished action, under its name; { $n } is how many conversations.
queue-done-read = { $n } marked read
queue-done-unread = { $n } marked unread
queue-done-starred = { $n } starred
queue-done-unstarred = { $n } unstarred
queue-done-moved = { $n } moved to “{ $name }”
# An action's conversations, opened from its row in Actions.
# The button back to the list of actions (a tooltip).
queue-back = Back to Actions
# The ✕ on a conversation still waiting its turn (a tooltip).
queue-thread-cancel = Cancel this conversation
# A conversation cancelled before it went out: it is back where it was.
queue-put-back = Put back
# Where an action's conversations are; { $n } is how many.
queue-sum-moved = { $n } moved
queue-sum-done = { $n } done
queue-sum-waiting = { $n } waiting
queue-sum-cancelled = { $n } canceled
# Under an action's conversations: what Cancel and Undo do; { $n } is how many conversations.
queue-footer-cancel = Cancel stops what’s left.
queue-footer-undo = Undo reverses all { $n }.
# When a finished action ended, after its line ("580 marked done · 2 min ago").
queue-ago-now = just now
queue-ago-minutes = { $n } min ago

# For screen readers: where one of an action's conversations is.
queue-item-waiting-a11y = Waiting
queue-item-sending-a11y = In progress
queue-item-done-a11y = Done
queue-item-failed-a11y = Failed
