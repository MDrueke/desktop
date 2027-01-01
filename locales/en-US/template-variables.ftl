# Variables in templates, as {{year}}, filled in when a template is put into a message.
# { $names } is a list of them as they are typed, the same in every language.

# Settings › Composing, under the templates.
template-variables-how = Nimbra fills in these variables when you insert a template: { $names }.
# A notice after inserting a template.
template-variables-missing = Nimbra could not fill in { $names }. Check your message before you send it.
# In place of compose-templates-replaces, when saving would lose the template's variables.
template-variables-lost = Replacing this template removes these variables from it: { $names }.
# Under that. { $own } is {{amount}} and { $backup } is {{to_first_name|there}}.
template-variables-own = Type any other name, such as { $own }, for what you fill in yourself. Nimbra asks before it sends a message that still has one. Add a backup for when there is no value: { $backup }.
# Above the composer's buttons, beside compose-cancel and compose-send-anyway.
template-variables-left = Your message still has { $names }. Fill in what is missing, or send it as it is.
