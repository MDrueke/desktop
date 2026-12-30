# Writing help: the user's own model (on this computer, their API key, or their installed
# Claude Code or Codex) summarizing, translating and editing mail. Settings › AI, the
# reader's card, and what went wrong.
# Greek: -secrets is stored with its article ("την Κλειδοθήκη"), which "σε" contracts
# with, so "in the Keychain" chooses by { $os }, as settings.ftl does.

## Where requests go

ai-provider-local = Σε αυτόν τον { -device }
ai-provider-anthropic = Anthropic API
ai-provider-openai = OpenAI API
ai-provider-gemini = Gemini API
ai-provider-custom = Άλλη υπηρεσία
ai-provider-claude-code = Claude Code
ai-provider-codex = Codex
ai-provider-antigravity = Antigravity
# The card's line naming where it ran, before the model: "On this Mac · qwen3.5:9b".
ai-source-local = Σε αυτόν τον { -device }

## Settings › AI

settings-tab-ai = AI
settings-ai-on = Βοήθεια γραφής
settings-ai-on-detail = Περιλήψεις, μεταφράσεις και διορθώσεις από ένα μοντέλο της επιλογής σας. Το Nimbra δεν έχει δικό του διακομιστή: τα αιτήματα πηγαίνουν μόνο εκεί που επιλέγετε.
settings-ai-missing-model = Επιλέξτε ένα μοντέλο παρακάτω. Μέχρι τότε, η Βοήθεια γραφής μένει κρυφή στην αλληλογραφία σας.
settings-ai-missing-key = Προσθέστε το κλειδί API σας παρακάτω. Μέχρι τότε, η Βοήθεια γραφής μένει κρυφή στην αλληλογραφία σας.
settings-ai-missing-program = Το πρόγραμμα δεν είναι εγκατεστημένο εκεί όπου ψάχνει το Nimbra. Εγκαταστήστε το και συνδεθείτε, ή επιλέξτε άλλον πάροχο. Μέχρι τότε, η Βοήθεια γραφής μένει κρυφή στην αλληλογραφία σας.
settings-ai-missing-address = Αυτή η διεύθυνση δεν μπορεί να χρησιμοποιηθεί: χρειάζεται https, ή απλό http προς το localhost. Μέχρι να διορθωθεί, η Βοήθεια γραφής μένει κρυφή στην αλληλογραφία σας.
settings-ai-provider = Πού πηγαίνουν τα αιτήματα
settings-ai-provider-label = Πάροχος
settings-ai-stays-local = Μένει σε αυτόν τον { -device }: τα μηνύματά σας δεν στέλνονται πουθενά.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-sends-to = Στέλνει τα μηνύματα για τα οποία ρωτάτε, και όσα βρίσκει το Nimbra για να απαντηθούν οι ερωτήσεις σας, στο { $provider }, με τους όρους του.
settings-ai-voice = Γράψιμο σαν εμένα
settings-ai-voice-detail-local = Δείχνει στο μοντέλο έως 10 μηνύματα που έχετε στείλει, ώστε τα κείμενά του να μοιάζουν δικά σας. Μένουν σε αυτόν τον { -device }.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-voice-detail = Δείχνει στο μοντέλο έως 10 μηνύματα που έχετε στείλει, ώστε τα κείμενά του να μοιάζουν δικά σας. Στέλνονται στο { $provider } μαζί με το αίτημά σας.
settings-ai-address = Διεύθυνση
settings-ai-address-local-detail = Η διεύθυνση όπου ακούει το Ollama, το LM Studio, το llama.cpp ή το Jan σε αυτόν τον { -device }.
settings-ai-address-detail = Η διεύθυνση της υπηρεσίας, συμβατή με OpenAI, που ξεκινά με https://.
settings-ai-address-invalid = Χρησιμοποιήστε διεύθυνση https:// ή http:// σε αυτόν τον { -device }.
settings-ai-detecting = Αναζήτηση για Ollama και LM Studio…
# { $runtimes }: the names of what answered, "Ollama, LM Studio".
settings-ai-detected = Εκτελείται τώρα: { $runtimes }
settings-ai-detected-none = Δεν εκτελείται τίποτα στις συνήθεις διευθύνσεις.
settings-ai-install-hint = Εγκαταστήστε το Ollama ή το LM Studio και κατεβάστε ένα μοντέλο, όπως το qwen3.5:9b ή το gemma4:12b.
settings-ai-key = Κλειδί API
settings-ai-key-placeholder = Επικολλήστε το κλειδί API σας
settings-ai-key-detail = Φυλάσσεται { $os ->
        [macos] στην Κλειδοθήκη
        [windows] στη Διαχείριση διαπιστευτηρίων των Windows
       *[linux] στην κλειδοθήκη σύνδεσης
    } και δεν εμφανίζεται ξανά.
settings-ai-key-optional = Μόνο αν το ζητά η υπηρεσία. Φυλάσσεται { $os ->
        [macos] στην Κλειδοθήκη
        [windows] στη Διαχείριση διαπιστευτηρίων των Windows
       *[linux] στην κλειδοθήκη σύνδεσης
    }.
settings-ai-key-saved = Αποθηκεύτηκε { $os ->
        [macos] στην Κλειδοθήκη
        [windows] στη Διαχείριση διαπιστευτηρίων των Windows
       *[linux] στην κλειδοθήκη σύνδεσης
    }.
settings-ai-key-elsewhere = Το αποθηκευμένο κλειδί είναι για { $address } και δεν στέλνεται σε αυτή την υπηρεσία. Επικολλήστε το δικό της κλειδί, αν το ζητά.
settings-ai-key-save = Αποθήκευση
settings-ai-key-forget = Αφαίρεση
settings-ai-model = Μοντέλο
settings-ai-model-default = Προεπιλογή
settings-ai-model-detail = Τα μοντέλα που σας προσφέρει αυτός ο πάροχος.
settings-ai-models-loading = Φόρτωση μοντέλων…
settings-ai-models-unavailable = Κανένα μοντέλο
settings-ai-models-none = Δεν προσφέρει μοντέλα.
settings-ai-models-none-local = Δεν υπάρχουν μοντέλα ακόμα. Κατεβάστε ένα και πατήστε Ανανέωση.
settings-ai-models-no-runtime = Δεν εκτελείται τίποτα. Ανοίξτε το Ollama ή το LM Studio και πατήστε Ανανέωση.
settings-ai-models-no-key = Αποθηκεύστε πρώτα το κλειδί API σας.
settings-ai-models-refused = Το κλειδί απορρίφθηκε.
settings-ai-refresh = Ανανέωση
settings-ai-limit = Όριο μήκους απάντησης
settings-ai-limit-detail = Το μέγιστο που μπορεί να γράψει ένα μοντέλο σε μία απάντηση, σε tokens, μαζί με τη σκέψη του. Αυξήστε το αν οι απαντήσεις σταματούν πριν τελειώσουν.
settings-ai-cli-program = Πρόγραμμα
settings-ai-cli-missing = Δεν βρέθηκε. Εγκαταστήστε το και συνδεθείτε, και μετά ανοίξτε το ξανά αυτό.
settings-ai-cli-model-detail = Προεπιλογή είναι το μοντέλο που διαλέγει το Claude Code. Τα άλλα είναι πάντα το νεότερό του σε κάθε είδος.
settings-ai-codex-model-detail = Το μοντέλο που διαλέγει για εσάς το Codex.
settings-ai-claude-code-note = Εκτελείται μέσω του δικού σας Claude Code, με το πρόγραμμα Claude σας και τους όρους της Anthropic. Το Nimbra δεν διαβάζει ποτέ τη σύνδεσή σας και δεν του δίνει κανένα εργαλείο.
settings-ai-codex-note = Εκτελείται μέσω του δικού σας Codex, με το πρόγραμμα ChatGPT ή το κλειδί σας και τους όρους της OpenAI. Το Nimbra δεν διαβάζει ποτέ τη σύνδεσή σας και το σταματά αν προσπαθήσει να χρησιμοποιήσει εργαλείο.
settings-ai-gemini-note = Πάρτε ένα κλειδί από το Google AI Studio, από ένα έργο Cloud με ενεργή χρέωση. Στη δωρεάν βαθμίδα της Google, ό,τι στέλνετε μπορεί να χρησιμοποιηθεί για τη βελτίωση των προϊόντων της και να διαβαστεί από αξιολογητές της.
settings-ai-antigravity-model-detail = Τα μοντέλα που προσφέρει το Antigravity σας. Προεπιλογή είναι αυτό που διαλέγει το ίδιο.
settings-ai-antigravity-note = Εκτελείται μέσω του δικού σας Antigravity, με τον λογαριασμό Google ή το κλειδί σας και τους όρους της Google. Το Nimbra δεν διαβάζει ποτέ τη σύνδεσή σας και το σταματά αν προσπαθήσει να χρησιμοποιήσει εργαλείο. Χρειάζεται την έκδοση 1.5.1 ή νεότερη.
settings-ai-try = Δοκιμή
settings-ai-try-detail = Διορθώνει μια σύντομη πρόταση, για να ελέγξει ότι απαντά.
settings-ai-try-button = Δοκιμή
settings-ai-try-running = Ερώτηση…
# { $answer }: the model's answer.
settings-ai-try-worked = Λειτουργεί: «{ $answer }»
settings-ai-facts = Πώς λειτουργεί
settings-ai-fact-server = Το Nimbra δεν έχει υπηρεσία AI ούτε ενδιάμεσο διακομιστή: μιλά απευθείας με τον πάροχο που επιλέγετε, με το δικό σας κλειδί ή τη σύνδεσή σας.
settings-ai-fact-review = Κανένα μοντέλο δεν στέλνει, δεν μετακινεί και δεν αλλάζει τίποτα. Βλέπετε πρώτα κάθε απάντηση και επιλέγετε τι θα κρατήσετε.
settings-ai-fact-tools = Τα μοντέλα παίρνουν μόνο το κείμενο για το οποίο ρωτάτε ή τα μηνύματα που βρίσκει το Nimbra για να απαντηθεί η ερώτησή σας: κανένα εργαλείο, κανένα αρχείο.

## The reader's card

ai-card-summary = Περίληψη
# { $language }: the language's own name, "Deutsch".
ai-card-translation = Μετάφραση · { $language }
ai-card-thinking = Σκέφτεται…
# After the model's name, on an answer written like the user's own emails ("Haiku · like 8 of your emails").
ai-card-voice = { $count ->
    [one] με βάση { $count } μήνυμά σας
   *[other] με βάση { $count } μηνύματά σας
}
ai-card-copy = Αντιγραφή
ai-card-again = Δοκιμάστε ξανά
ai-card-close = Κλείσιμο
ai-card-open-settings = Άνοιγμα Ρυθμίσεων
# { $provider }: a company ("Anthropic") or a service's address.
ai-card-notice = Η συζήτηση θα σταλεί στο { $provider }, με τους όρους του. Θα ερωτηθείτε μόνο μία φορά.
ai-card-continue = Συνέχεια
ai-card-cancel = Ακύρωση
ai-menu-summarize = Περίληψη
ai-menu-translate = Μετάφραση μηνύματος
ai-menu-translate-to = Μετάφραση σε…
ai-language-search = Αναζήτηση γλωσσών
# The last row of the list of languages while the search names none of them:
# { $language } is what was typed, used as the language.
ai-menu-translate-typed = Μετάφραση σε «{ $language }»
ai-review-go = Έναρξη

## The composer's writing help: ⌘J's menu and the card above the message

ai-compose-tip = Βοήθεια γραφής
ai-menu-write = Σύνταξη…
ai-menu-tone = Αλλαγή ύφους…
ai-menu-ask = Αλλαγή…
ai-menu-back = Πίσω
ai-action-write = Σύνταξη
ai-action-reply = Απάντηση
ai-action-improve = Βελτίωση
ai-action-fix-grammar = Διόρθωση γραμματικής
ai-action-shorten = Συντόμευση
ai-action-expand = Επέκταση
ai-action-ask = Αλλαγή
ai-tone-friendlier = Πιο φιλικό
ai-tone-more-formal = Πιο επίσημο
ai-tone-more-direct = Πιο άμεσο
ai-tone-more-confident = Πιο σίγουρο
ai-card-title = Βοήθεια γραφής
ai-ask-write = Τι πρέπει να λέει;
ai-ask-ask = Τι πρέπει να αλλάξει;
# { $provider }: a company ("Anthropic") or a service's address.
ai-review-notice = Ό,τι γράψατε και η συζήτηση στην οποία απαντάτε θα σταλούν στο { $provider }, με τους όρους του. Θα ερωτηθείτε μόνο μία φορά.
# The same, with Settings › AI › Write like me on.
ai-review-notice-voice = Ό,τι γράψατε, η συζήτηση στην οποία απαντάτε και έως 10 μηνύματα που έχετε ήδη στείλει, ως παραδείγματα του τρόπου που γράφετε, θα σταλούν στο { $provider }, με τους όρους του. Θα ερωτηθείτε μόνο μία φορά.
ai-review-nothing = Γράψτε πρώτα κάτι ή επιλέξτε το κείμενο που θα αλλάξει.
ai-review-replace = Αντικατάσταση
ai-review-insert = Εισαγωγή
ai-review-apply-tip = Προσθήκη στο μήνυμα
ai-review-stop = Διακοπή
ai-review-discard = Απόρριψη

## Fix grammar, in the message itself: the bar over it, and each correction's own box

ai-fix-word = Μια διόρθωση
ai-fix-working = Διόρθωση…
ai-fix-previous = Προηγούμενη διόρθωση
ai-fix-next = Επόμενη διόρθωση
ai-fix-original = Αρχικό
ai-fix-reject = Απόρριψη
ai-fix-accept = Αποδοχή
ai-fix-accepted = Οι διορθώσεις έγιναν δεκτές
ai-fix-rejected = Το κείμενό σας επανήλθε
ai-fix-none = Δεν βρέθηκαν λάθη
ai-fix-put-back = Επαναφορά
ai-fix-correct = Διόρθωση
ai-fix-count = { $count ->
    [one] { $count } διόρθωση
    *[other] { $count } διορθώσεις
}

# The same, once writing help changed the message any other way (shorter, as asked, translated)
ai-edit-word = Μια αλλαγή
ai-edit-previous = Προηγούμενη αλλαγή
ai-edit-next = Επόμενη αλλαγή
ai-edit-accepted = Οι αλλαγές έγιναν δεκτές
ai-edit-none = Δεν υπάρχει κάτι να αλλάξει
ai-edit-count = { $count ->
    [one] { $count } αλλαγή
    *[other] { $count } αλλαγές
}

## What went wrong (`AiError`)

ai-error-not-set-up = Η βοήθεια γραφής δεν έχει ρυθμιστεί ακόμα: επιλέξτε πάροχο και μοντέλο στις Ρυθμίσεις › AI.
ai-error-bad-endpoint = Αυτή η διεύθυνση δεν μπορεί να χρησιμοποιηθεί. Χρησιμοποιήστε https://, ή http:// μόνο σε αυτόν τον { -device }.
ai-error-unreachable = Δεν απάντησε τίποτα. Εκτελείται το μοντέλο και είστε συνδεδεμένοι στο διαδίκτυο;
ai-error-unauthorized = Το κλειδί ή η σύνδεση απορρίφθηκε.
ai-error-rate-limited = Ο πάροχος είναι απασχολημένος ή εξαντλήθηκε το όριο του προγράμματός σας. Δοκιμάστε ξανά αργότερα.
ai-error-no-such-model = Αυτό το μοντέλο δεν είναι διαθέσιμο. Επιλέξτε άλλο στις Ρυθμίσεις › AI.
ai-error-too-long = Είναι πολύ μεγάλο για αυτό το μοντέλο.
ai-error-provider = Ο πάροχος δεν μπόρεσε να απαντήσει αυτή τη φορά.
ai-error-bad-answer = Δεν ήταν δυνατή η ανάγνωση της απάντησης.
ai-error-cli-missing = Το πρόγραμμα δεν είναι εγκατεστημένο εκεί που ψάχνει το Nimbra.
ai-error-cli-signed-out = Δεν είναι συνδεδεμένο. Ανοίξτε το σε ένα τερματικό και συνδεθείτε πρώτα.
ai-error-tool-refused = Προσπάθησε να χρησιμοποιήσει ένα εργαλείο, οπότε το Nimbra το σταμάτησε.
ai-error-cli-outdated = Αυτή η έκδοση είναι πολύ παλιά για το Nimbra. Ενημερώστε την και δοκιμάστε ξανά.
ai-error-cli-extras = Έχει ρυθμισμένα hooks ή διακομιστές MCP, που θα μπορούσαν να εκτελεστούν πριν τα σταματήσει το Nimbra. Αφαιρέστε τα ή διαλέξτε άλλον πάροχο.
ai-error-timed-out = Δεν ήρθε απάντηση εγκαίρως.
ai-error-cancelled = Διακόπηκε.

## An answer stopped at the limit (Settings › AI) before it was finished

# { $limit }: the limit in tokens, its thousands grouped ("10,000"); always a round number of thousands.
ai-limit-reached = Η απάντηση έφτασε το όριο των { $limit } tokens και σταμάτησε πριν ολοκληρωθεί.
ai-limit-change = Αλλαγή ορίου

## The panel beside the mail (ask_panel.rs)

ask-title = Ερώτηση
ask-placeholder = Ένα μήνυμα προς εύρεση, μια ερώτηση…
# The field once something was asked: a correction ("no, the whole year") or another question.
ask-placeholder-next = Διευκρινίστε ή ρωτήστε κάτι άλλο…
# Over questions about the email that is open. { $subject }: its subject.
ask-about-open = Για το «{ $subject }»
# Over questions about every email.
ask-about-all = Σε όλα τα μηνύματά σας
ask-new = Νέα συζήτηση
ask-send = Ερώτηση
ask-stopped = Διακόπηκε.
ask-suggest-find = Βρες τα τιμολόγια του προηγούμενου μήνα
ask-suggest-week = Τι σημαντικό ήρθε αυτή την εβδομάδα;
ask-suggest-todo = Τι πρέπει να κάνω;
ask-suggest-reply = Ετοίμασε μια απάντηση
ask-needs-model = Επιλέξτε στις Ρυθμίσεις › AI το μοντέλο που απαντά.
# { $provider }: a company ("Anthropic") or a service's address.
ask-notice = Οι ερωτήσεις σας θα στέλνονται στον πάροχο { $provider }, με τους όρους του. Όταν πρέπει να διαβαστούν μηνύματα για την απάντηση, θα στέλνονται κι αυτά εκεί. Θα ερωτηθείτε μόνο μία φορά.
ask-replying = Η απάντηση είναι ανοιχτή. Το προτεινόμενο κείμενο γράφεται εκεί: διαβάστε το πριν το στείλετε.
ask-reply-busy = Ολοκληρώστε ή κλείστε πρώτα το μήνυμα που γράφετε.
# The model's answer could not be used.
ask-unclear = Το μοντέλο δεν κατάλαβε. Δοκιμάστε ξανά ή πείτε το αλλιώς.
ask-looking = Αναζήτηση…
ask-found = { $n ->
    [one] Βρέθηκε { $count } μήνυμα. Είναι στη λίστα.
   *[other] Βρέθηκαν { $count } μηνύματα. Είναι στη λίστα.
}
ask-found-about = Βρέθηκαν περίπου { $count } μηνύματα. Είναι στη λίστα.
ask-found-none = Δεν βρέθηκε μήνυμα.
ask-wider-dates = Αναζήτηση σε κάθε ημερομηνία
ask-wider-words = Αναζήτηση χωρίς τις λέξεις
ask-read = { $count ->
    [0] Το AI δεν διάβασε κανένα μήνυμα
    [one] Το AI διάβασε { $count } μήνυμα
   *[other] Το AI διάβασε { $count } μηνύματα
}
# When not all that was found was read. { $found }: how many were found.
ask-read-of = Μηνύματα που διάβασε το AI: { $count } από τα { $found } που βρέθηκαν
# { $found }: how many were counted, and there are more.
ask-read-of-more = Μηνύματα που διάβασε το AI: { $count }, ενώ βρέθηκαν πάνω από { $found }
# A button: has the AI read { $count } more of the emails found, and answer again.
ask-read-more = Ανάγνωση { $count } ακόμα
# A button: opens a reply to { $name }, who wrote the email the answer comes from.
ask-reply-to = Απάντηση σε { $name }
# { $provider }: the company whose model was asked, such as Anthropic.
ask-sealed = { $count ->
    [one] Ένα μήνυμα που βρέθηκε είναι κρυπτογραφημένο και δεν στάλθηκε στον πάροχο { $provider }. Η απάντηση μπορεί να είναι ελλιπής.
   *[other] { $count } μηνύματα που βρέθηκαν είναι κρυπτογραφημένα και δεν στάλθηκαν στον πάροχο { $provider }. Η απάντηση μπορεί να είναι ελλιπής.
}
# { $what }: what was looked for, as the ask-with- messages say it: "from Orange, “invoice”".
ask-step-searched = Αναζήτηση: { $what }
ask-step-read = Ανάγνωση του «{ $subject }»
ask-with-word = «{ $word }»
ask-with-from = από { $who }
ask-with-to = προς { $who }
ask-with-person = με { $who }
ask-with-subject = θέμα «{ $word }»
ask-with-attachment = με συνημμένο
ask-with-since = από { $day }
ask-with-before = πριν από { $day }
ask-with-not = όχι { $what }
ask-with-or = ή
