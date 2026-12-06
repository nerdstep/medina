// The formatting that the apps share is in config/oxfmtrc.json. oxfmt has no `extends`, so each
// app imports it in an oxfmt.config.ts like this one.
import shared from './config/oxfmtrc.json' with { type: 'json' }

export default shared
