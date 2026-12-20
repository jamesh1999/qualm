Apply the rule below to the file, judging it line by line.

<file>
{file}
</file>

The rule, {rule_name}, states:

<rule>
{rule_prompt}
</rule>

List the violations of this rule in the file as a JSON array. Each element of the array is an object with the fields `line` (the one-based number of the line), `reason` (why the line does or does not break the rule) and `violation` (whether it does), in that order.
