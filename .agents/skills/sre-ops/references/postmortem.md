# Postmortem template

Part of the skill `sre-ops`. Copy the block, fill each part, and keep it blameless: name the system and the gap, not a person.

```markdown
# Postmortem: <title> (<P-level>, <date>)
## Summary
<2 sentences: what users saw, for how long.>
## Timeline (UTC)
- <time> introduced: <commit or change>
- <time> detected: <how>
- <time> mitigated: <action>
- <time> resolved
## Root cause
<What failed. Why. Why tests, review, or alerts did not catch it.>
## Impact
<Users or requests affected, data affected, duration.>
## Actions
| Action | Type (detect / prevent / mitigate) | Owner | Due |
|---|---|---|---|
```
