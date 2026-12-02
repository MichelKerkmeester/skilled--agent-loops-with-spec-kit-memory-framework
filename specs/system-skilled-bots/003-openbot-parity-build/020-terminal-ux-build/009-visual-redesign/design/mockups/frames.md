# Target frames

### M01 activity-rows

Note: Activity with rows at 140x40: the bots sidebar, the list with the ask under its row and the bot page of the selected row as the card.
Orca: Sidebar bot row: picture, name and age on one line, its newest line under it, healthy states unmarked (src/renderer/src/components/bots/BotSidebarRow.tsx:21-58). Activity section: muted heading with its count, then icon, title, age at the right and a second line (src/renderer/src/components/bots/ActivitySection.tsx:30-50 and ActivityRowButton.tsx:18-60). Bot panel: picture, name and its now line, then Needs you, Activity and Upcoming (src/renderer/src/components/bots/BotPanelHeader.tsx:54-85 and BotUpcomingSection.tsx:1-4)

```frame id=M01 name=activity-rows cols=140 rows=40 before=05-activity-rows caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}
{m|────────}{b|━━━━━━━━━━}{m|─────────────┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Activity}  {m|2 need you · 1 working · 1 failed}       {m|╭─ }{t| H } {b|hello} {m|──────────────────────────────────────────╮}
                               {m|│}                                                   {m|│} {q|● }{b|1 needs you}                                        {m|│}
 {t| A } archive                   {m|│} {m|Needs you}  {m|2}                                      {m|│}                                                      {m|│}
     {m|Last run ended 6d ago}     {m|│} {b|❯} {q|●} {b|hello}                                 {m|6d ago}  {m|│} {m|Needs you  1}                                         {m|│}
                               {m|│}     {m|Ship the release?}                             {m|│} {q|● }{b|Ship the release?}                                  {m|│}
 {t| D } digest             {m|6d ago} {m|│}   {q|●} digest                                {m|6d ago}  {m|│}   {m|Wants your approval · Alt+2 → inbox}                {m|│}
     {q|●} {m|Which channel?}          {m|│}     {m|Which channel?}                                {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|This run}                                             {m|│}
{b|▌}{t| H } {b|hello}              {m|6d ago} {m|│} {m|Working}  {m|1}                                        {m|│} {m|state     }needs you                                  {m|│}
{b|▌}    {q|●} {m|Ship the release?}       {m|│}   {w|◑} nightly-report                           {m|now}  {m|│} {m|when      }6d ago  {m|2026-11-25T21:12:04Z}               {m|│}
                               {m|│}                                                   {m|│} {m|actor     }ada                                        {m|│}
 {t| N } nightly-report        {m|now} {m|│} {m|Scheduled}  {m|2}                                      {m|│} {m|identity  }skilled-scratch/hello                      {m|│}
     {w|◑} {m|Working}                 {m|│}   {m|◌} digest                                {m|6d ago}  {m|│} {m|run       }20261125T211204Z-7c1e9a40                  {m|│}
                               {m|│}   {m|◌} nightly-report                        {m|6d ago}  {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|Activity  1}                                          {m|│}
                               {m|│} {m|Done}  {m|1}                                           {m|│} {m|✓} Done                                        {m|6d ago} {m|│}
                               {m|│}   {m|✓} hello                                 {m|6d ago}  {m|╰──────────────────────────────────────────────────────╯}
                               {m|│}
                               {m|│} {m|Stopped}  {m|1}
                               {m|│}   {m|⊘} archive                               {m|6d ago}
                               {m|│}
                               {m|│} {m|Failed}  {m|1}
                               {m|│}   {f|✗} nightly-report                        {m|6d ago}
                               {m|│}
                               {m|│} {m|Recurring}  {m|2}
                               {m|│}   {m|↻} digest                              {m|every 6h}
                               {m|│}   {m|↻} nightly-report                   {m|daily 02:00}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
 {m|1 working · read 0s ago}                                                                                       {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M02 inbox-rows

Note: Inbox with rows at 140x40: approvals first, then questions, then expired, with the whole question on the card.
Orca: Needs you group: approvals first, then questions, a glyph and the ask on one line (src/renderer/src/components/bots/BotNeedsYouSection.tsx:1-3 and BotNeedRow.tsx:63-180)

```frame id=M02 name=inbox-rows cols=140 rows=40 before=10-inbox-rows caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox (2)}   {m|3 Routines}   {m|4 Chat}
{m|─────────────────────}{b|━━━━━━━━━━}{m|┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Inbox}  {m|2 need you · 1 expired}                     {m|╭─ }{t| H } {b|hello} {m|──────────────────────────────────────────╮}
                               {m|│}                                                   {m|│} {m|Wants your approval}                                  {m|│}
 {t| A } archive                   {m|│} {m|Permission needed}  {m|1}                              {m|│}                                                      {m|│}
     {m|Last run ended 6d ago}     {m|│} {b|❯} {q|●} {b|Ship the release?}                     {m|6d ago}  {m|│} {b|Ship the release?}                                    {m|│}
                               {m|│}     {t| H } {m|hello}                                     {m|│}                                                      {m|│}
 {t| D } digest             {m|6d ago} {m|│}                                                   {m|│} {m|kind      }decision                                   {m|│}
     {q|●} {m|Which channel?}          {m|│} {m|Waiting for you}  {m|1}                                {m|│} {m|asked     }6d ago  {m|2026-11-25T21:12:04Z}               {m|│}
                               {m|│}   {q|●} Which channel?                        {m|6d ago}  {m|│} {m|expires   }2026-11-26T21:12:04Z                       {m|│}
{b|▌}{t| H } {b|hello}              {m|6d ago} {m|│}     {t| D } {m|digest}                                    {m|│} {m|item      }20261125T211204Z-7c1e9a40                  {m|│}
{b|▌}    {q|●} {m|Ship the release?}       {m|│}                                                   {m|│}                                                      {m|│}
                               {m|│} {m|Expired}  {m|1}                                        {m|│} Enter {m|answers it.}                                    {m|│}
 {t| N } nightly-report            {m|│}     {m|Delete the old runs?}                  {m|6d ago}  {m|╰──────────────────────────────────────────────────────╯}
     {f|✗} {m|Last run failed 6d ago}  {m|│}     {m|archive}
                               {m|│}
                               {m|│}     {m|Expired items stay listed and cannot be}
                               {m|│}     {m|answered.}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
 {m|Activity read 2m ago}   
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page · }Enter {m|open}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M03 inbox-detail

Note: Inbox detail at 140x40: the choice item is selected, so the card shows its numbered options.
Orca: Needs you group: approvals first, then questions, a glyph and the ask on one line (src/renderer/src/components/bots/BotNeedsYouSection.tsx:1-3 and BotNeedRow.tsx:63-180)

```frame id=M03 name=inbox-detail cols=140 rows=40 before=59-detail-wide caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox (2)}   {m|3 Routines}   {m|4 Chat}
{m|─────────────────────}{b|━━━━━━━━━━}{m|┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Inbox}  {m|2 need you · 1 expired}                     {m|╭─ }{t| D } {b|digest} {m|─────────────────────────────────────────╮}
                               {m|│}                                                   {m|│} {m|Waiting for your answer}                              {m|│}
 {t| A } archive                   {m|│} {m|Permission needed}  {m|1}                              {m|│}                                                      {m|│}
     {m|Last run ended 6d ago}     {m|│}   {q|●} Ship the release?                     {m|6d ago}  {m|│} {b|Which channel?}                                       {m|│}
                               {m|│}     {t| H } {m|hello}                                     {m|│}                                                      {m|│}
{b|▌}{t| D } {b|digest}             {m|6d ago} {m|│}                                                   {m|│} {m|1 }email                                              {m|│}
{b|▌}    {q|●} {m|Which channel?}          {m|│} {m|Waiting for you}  {m|1}                                {m|│} {m|2 }chat                                               {m|│}
                               {m|│} {b|❯} {q|●} {b|Which channel?}                        {m|6d ago}  {m|│}                                                      {m|│}
 {t| H } hello              {m|6d ago} {m|│}     {t| D } {m|digest}                                    {m|│} {m|kind      }choice                                     {m|│}
     {q|●} {m|Ship the release?}       {m|│}                                                   {m|│} {m|asked     }6d ago  {m|2026-11-25T21:05:04Z}               {m|│}
                               {m|│} {m|Expired}  {m|1}                                        {m|│} {m|expires   }2026-11-26T21:05:04Z                       {m|│}
 {t| N } nightly-report            {m|│}     {m|Delete the old runs?}                  {m|6d ago}  {m|│} {m|item      }20261125T210504Z-3f9d2b11                  {m|│}
     {f|✗} {m|Last run failed 6d ago}  {m|│}     {m|archive}                                       {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} Enter {m|answers it.}                                    {m|│}
                               {m|│}     {m|Expired items stay listed and cannot be}       {m|╰──────────────────────────────────────────────────────╯}
                               {m|│}     {m|answered.}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
 {m|Activity read 2m ago}   
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page · }Enter {m|open}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M04 routines-rows

Note: Routines with rows at 140x40: four lines a routine, the failed outcome in bold text and the routine card.
Orca: Upcoming: failed first, then running, then soonest, one line each with the next time at its end (src/renderer/src/components/bots/BotUpcomingSection.tsx:1-4 and bot-upcoming-copy.ts:42-67)

```frame id=M04 name=routines-rows cols=140 rows=40 before=15-routines-rows caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox }{b|(2)}   {m|3 }{b|Routines}   {m|4 Chat}
{m|───────────────────────────────┬───}{b|━━━━━━━━━━}{m|───────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Routines}  {m|2 routines}                              {m|╭─ }{t| D } {b|digest} {m|─────────────────────────────────────────╮}
                               {m|│}                                                   {m|│} {m|what       }the morning digest                        {m|│}
 {t| A } archive                   {m|│} {b|❯} {m|✓} {b|digest}                              {m|every 6h}  {m|│} {m|starts     }every 6h                                  {m|│}
     {m|Last run ended 6d ago}     {m|│}     tell {m|· until }"the digest is sent"             {m|│} {m|does       }tell                                      {m|│}
                               {m|│}     {m|next 2026-12-01T00:15:00Z}                     {m|│} {m|until      }the digest is sent                        {m|│}
{b|▌}{t| D } {b|digest}             {m|6d ago} {m|│}     {m|enabled · streak 0 · last completed}           {m|│} {m|until met  }-                                         {m|│}
{b|▌}    {q|●} {m|Which channel?}          {m|│}                                                   {m|│} {m|streak     }0                                         {m|│}
                               {m|│}   {f|✗} nightly-report                   {m|daily 02:00}  {m|│} {m|next       }2026-12-01T00:15:00Z                      {m|│}
 {t| H } hello              {m|6d ago} {m|│}     act {m|· until }"the report is filed"             {m|│} {m|last run   }20261130T181500Z-digest                   {m|│}
     {q|●} {m|Ship the release?}       {m|│}     {m|next 2026-12-01T02:00:00Z}                     {m|│}            {m|completed}                                 {m|│}
                               {m|│}     {m|enabled · streak 1 · last }{b|failed}              {m|│} {m|last fire  }2026-11-30T18:15:00Z on-time              {m|│}
 {t| N } nightly-report            {m|│}                                                   {m|│} {m|missed     }0                                         {m|│}
     {f|✗} {m|Last run failed 6d ago}  {m|│}                                                   {m|│} {m|switch     }enabled                                   {m|│}
                               {m|│}                                                   {m|╰──────────────────────────────────────────────────────╯}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
 {m|Activity read 2m ago}                                                                                          {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M05 chat-reply

Note: Chat with a reply at 140x40: the transcript starts at the top of the pane, the operator message in a muted bubble at the right edge, the reply plain under its mark, the folded ask above the composer at the bottom. The card adds the bot's open ask and its last run to the chat fields.
Orca: Chat: the transcript scrolls from the top of its pane with the composer pinned under it (src/renderer/src/components/native-chat/NativeChatTranscriptViewport.tsx:59), your own message in a bordered bubble of at most 80 percent, the reply plain (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19). Folded ask: one line above the composer (mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx:19)

```frame id=M05 name=chat-reply cols=140 rows=40 before=27-chat-rows caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 }{b|Chat}
{m|───────────────────────────────┬────────────────}{b|━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Chat}  {m|hello · 4 messages}                                    {m|╭─ }{t| H } {b|hello} {m|────────────────────────────────╮}
                               {m|│}                                                             {m|│} {q|● }{b|1 needs you}                              {m|│}
 {t| A } archive                   {m|│}                  {m|╭─ }{b|ada }{m|→ hello  21:02} {m|──────────────────╮}  {m|│}                                            {m|│}
     {m|Last run ended 6d ago}     {m|│}                  {m|│} what changed on main since yesterday? {m|│}  {m|│} {m|Needs you  1}                               {m|│}
                               {m|│}                  {m|╰───────────────────────────────────────╯}  {m|│} {q|● }{b|Ship the release?}                        {m|│}
 {t| D } digest             {m|6d ago} {m|│}                                                             {m|│}   {m|Wants your approval · Alt+2 → inbox}      {m|│}
     {q|●} {m|Which channel?}          {m|│} {m|✓} {b|hello}  {m|21:03}                                              {m|│}                                            {m|│}
                               {m|│}     Three merges: the lint fix, the changelog and the CI    {m|│} {m|This chat}                                  {m|│}
{b|▌}{t| H } {b|hello}              {m|6d ago} {m|│}     cache bump.                                             {m|│} {m|conversation  }hello                        {m|│}
{b|▌}    {q|●} {m|Ship the release?}       {m|│}                                                             {m|│} {m|default bot   }hello                        {m|│}
                               {m|│}              {m|╭─ }{b|ada }{m|→ digest  21:04} {m|─────────────────────╮}  {m|│} {m|messages      }4                            {m|│}
 {t| N } nightly-report            {m|│}              {m|│} @digest summarize the open review threads {m|│}  {m|│} {m|last reply    }digest · 21:04               {m|│}
     {f|✗} {m|Last run failed 6d ago}  {m|│}              {m|╰───────────────────────────────────────────╯}  {m|│} {m|run           }20261125T210410Z-c2a81f3e    {m|│}
                               {m|│}                                                             {m|│} {m|file          }conversations/hello.jsonl    {m|│}
                               {m|│} {m|✓} {b|digest}  {m|21:04}                                             {m|│}                                            {m|│}
                               {m|│}     Two threads wait on you: the release notes and the      {m|│} {m|Last run}                                   {m|│}
                               {m|│}     cache key.                                              {m|│} {m|when          }6d ago  {m|2026-11-25T21:12:04Z} {m|│}
                               {m|│}                                                             {m|│} {m|reason        }awaiting-decision            {m|│}
                               {m|│}                                                             {m|╰────────────────────────────────────────────╯}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│} {q|● }{m|hello asks: }Ship the release? {m|· Alt+2 → inbox}
                               {m|│} {m|╭─ hello} {m|────────────────────────────────────────────────╮}
                               {m|│} {m|│} {m|❯ Enter to type}                                        {m|│}
                               {m|│} {m|╰────────────────────────────────────────────────────────╯}
 {m|Activity read 2m ago}                                                                                          {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ {m|scroll · }PgUp/PgDn {m|page · }Enter {m|type}
 {m|/ commands · ? help · b bot · Ctrl+C exit · Ctrl+D exit}
```

### M06 overlay-approval

Note: Approval at 140x40: the docked card in the main pane, its border bright because it holds the keys, the body behind it muted.
Orca: Approval card: one card per ask, a title, the request and the replies as rows of one group (mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-44)

```frame id=M06 name=overlay-approval cols=140 rows=40 before=40-overlay-approval caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox (2)}   {m|3 Routines}   {m|4 Chat}
{m|─────────────────────}{b|━━━━━━━━━━}{m|┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots  4                       │ Inbox  2 need you · 1 expired}
                               {m|│}
  {m|A  archive                   │ Permission needed  1}
     {m|Last run ended 6d ago     │ ❯ ● Ship the release?                     6d ago}
                               {m|│      H  hello}
  {m|D  digest             6d ago │}
     {m|● Which channel?          │ Waiting for you  1}
                               {m|│   ● Which channel?                        6d ago}
{m|▌ H  hello              6d ago │      D  digest}
{m|▌    ● Ship the release?       │}
                               {m|│ Expired  1}
  {m|N  nightly-report            │     Delete the old runs?                  6d ago}
     {m|✗ Last run failed 6d ago  │     archive}
                               {m|│}
                               {m|│     Expired items stay listed and cannot be}
                               {m|│     answered.}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│ }{b|╭─ Permission needed} {b|────────────────────────────────────────────────────────────────────────────────────╮}
                               {m|│ }{b|│} {t| H } {m|hello · open · 6d ago}                                                                              {b|│}
                               {m|│ }{b|│}                                                                                                        {b|│}
                               {m|│ }{b|│} {b|Ship the release?}                                                                                      {b|│}
                               {m|│ }{b|│}                                                                                                        {b|│}
                               {m|│ }{b|│}   {m|1. }Approve once                                                                                      {b|│}
                               {m|│ }{b|│}   {m|2. }Deny                                                                                              {b|│}
                               {m|│ }{b|│}   {m|3. }Type an answer…                                                                                   {b|│}
                               {m|│ }{b|│}                                                                                                        {b|│}
                               {m|│ }{b|│} {m|status   ready}                                                                                         {b|│}
                               {m|│ }{b|╰────────────────────────────────────────────────────────────────────────────────────────────────────────╯}
                               {m|│}
 {m|Activity read 2m ago}
 ↑↓ {m|move · }1-9 {m|pick · }t {m|type · }n {m|deny · }y {m|approve once · }Esc {m|close}
 Enter {m|pick · }PgUp/PgDn {m|page · }Ctrl+C {m|close · }Ctrl+D {m|exit}
```

### M07 first-run

Note: First run at 140x40: the card centred in the body, the three next commands on it and the four tabs under it with what fills each one. No sidebar, because there is no bot to list.
Orca: Landing page: the card and its list centred in the window, each action beside its key (src/renderer/src/components/onboarding/landing/Landing.tsx:254-285 and landing-layout.tsx:36-55). First bot card: Your AI teammate and one button (src/renderer/src/components/bots/SidebarBotsEmptyState.tsx:39-57)

```frame id=M07 name=first-run cols=140 rows=40 before=16-first-run caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox}   {m|3 Routines}   {m|4 Chat}                                                                                   {m|0 bots}
{m|────────}{b|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}








                                {m|╭─ }{b|Your AI teammate} {m|───────────────────────────────────────────────────────╮}
                                {m|│} {b|No bot in this repository yet.}                                           {m|│}
                                {m|│}                                                                          {m|│}
                                {m|│} {m|✓}  bots CLI       {m|answered the status read}                               {m|│}
                                {m|│} {m|◌}  status index   {m|not built yet}                                          {m|│}
                                {m|│}                   {m|run  }{b|bots status --rebuild}                             {m|│}
                                {m|│} {m|◌}  bot            {m|none installed}                                         {m|│}
                                {m|│}                   {m|run  }{b|/bots:create  }{m|to write the first one}              {m|│}
                                {m|│}                                                                          {m|│}
                                {m|│} {b|bots setup }{m|sets up this repository and its first bot.}                    {m|│}
                                {m|╰──────────────────────────────────────────────────────────────────────────╯}

                                  {m|The tabs fill in once a bot is installed.}

                                  {m|1}  Activity   {m|A run appears here once a bot has run.}
                                  {m|2}  Inbox      {m|A bot that needs an answer appears here.}
                                  {m|3}  Routines   {m|What a bot does, when it starts and when it is done.}
                                  {m|4}  Chat       {m|Write to a bot and read its reply.}









 {m|0 working · read 0s ago}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M08 activity-empty

Note: Empty Activity at 140x40: the muted glyph, the bold title and the two sentence lines centred in the main pane, with no card and no rule beside it.
Orca: Empty list: one glyph, a title and a muted sentence, centred (src/renderer/src/components/bots/items/BotItemsSection.tsx:93-102)

```frame id=M08 name=activity-empty cols=140 rows=40 before=04-activity-empty caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}
{m|────────}{b|━━━━━━━━━━}{m|─────────────┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Activity}
                               {m|│}
 {t| A } archive                   {m|│}
     {m|Last run ended 6d ago}     {m|│}
                               {m|│}
 {t| D } digest             {m|6d ago} {m|│}
     {q|●} {m|Which channel?}          {m|│}
                               {m|│}
 {t| H } hello              {m|6d ago} {m|│}
     {q|●} {m|Ship the release?}       {m|│}
                               {m|│}
 {t| N } nightly-report            {m|│}                                                     {m|◌}
     {f|✗} {m|Last run failed 6d ago}  {m|│}
                               {m|│}                                                {b|No items yet}
                               {m|│}                          {m|When a bot takes on something for you, it shows up here}
                               {m|│}                             {m|with what it is doing and what it needs from you.}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
 {m|0 working · read 0s ago}                                                                                       {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M09 narrow-100

Note: Activity at 100x30: no sidebar, the list in 50 columns and the bot page of the selected row beside it in 46.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70)

```frame id=M09 name=narrow-100 cols=100 rows=30 before=74-narrow caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}                                       {m|4 bots}
{m|────────}{b|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────}
 {b|Activity}  {m|2 need you · 1 working · 1 failed}         {m|╭─ }{t| H } {b|hello} {m|────────────────────────────────╮}
                                                     {m|│} {q|● }{b|1 needs you}                              {m|│}
 {m|Needs you}  {m|2}                                        {m|│}                                            {m|│}
 {b|❯} {q|●} {b|hello}                                  {m|6d ago}   {m|│} {m|Needs you  1}                               {m|│}
     {m|Ship the release?}                               {m|│} {q|● }{b|Ship the release?}                        {m|│}
   {q|●} digest                                 {m|6d ago}   {m|│}   {m|Wants your approval · Alt+2 → inbox}      {m|│}
     {m|Which channel?}                                  {m|│}                                            {m|│}
 {m|Working}  {m|1}                                          {m|│} {m|This run}                                   {m|│}
   {w|◑} nightly-report                            {m|now}   {m|│} {m|state     }needs you                        {m|│}
 {m|Scheduled}  {m|2}                                        {m|│} {m|when      }6d ago  {m|2026-11-25T21:12:04Z}     {m|│}
   {m|◌} digest                                 {m|6d ago}   {m|│} {m|actor     }ada                              {m|│}
   {m|◌} nightly-report                         {m|6d ago}   {m|│} {m|identity  }skilled-scratch/hello            {m|│}
 {m|Done}  {m|1}                                             {m|│} {m|run       }20261125T211204Z-7c1e9a40        {m|│}
   {m|✓} hello                                  {m|6d ago}   {m|│}                                            {m|│}
 {m|Stopped}  {m|1}                                          {m|│} {m|Activity  1}                                {m|│}
   {m|⊘} archive                                {m|6d ago}   {m|│} {m|✓} Done                              {m|6d ago} {m|│}
 {m|Failed}  {m|1}                                           {m|╰────────────────────────────────────────────╯}
   {f|✗} nightly-report                         {m|6d ago}
 {m|Recurring}  {m|2}
   {m|↻} digest                               {m|every 6h}
   {m|↻} nightly-report                    {m|daily 02:00}




 {m|1 working · read 0s ago}                                               {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M10 floor-24x8

Note: The 24x8 floor: the top bar collapses to digits, one Activity row shows and the status row carries the short notice.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70)

```frame id=M10 name=floor-24x8 cols=24 rows=8 before=77-tight-activity caret=none light=no
 {m|1 }{b|Activity}  {b|2}  {m|3}  {m|4}
{m|─}{b|━━━━━━━━━━}{m|─────────────}
 {b|Activity}

 {b|❯} {q|●} {b|hello}       {m|6d ago}
   {q|● }{b|2 need you }{m|· Alt+2}
 Alt+1..4 {m|tabs}
 {m|? help · Ctrl+D exit}
```

### M11 inbox-empty

Note: Empty Inbox at 140x40: the tab carries no count and the centred all clear line stands alone in the main pane. Activity is not the open tab, so every sidebar line is a last result with its age and the status row gives the age of the Activity read.
Orca: All clear line: Nothing needs you (src/renderer/src/components/bots/items/BotItemsAllClear.tsx:15)

```frame id=M11 name=inbox-empty cols=140 rows=40 before=09-inbox-empty caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox}   {m|3 Routines}   {m|4 Chat}
{m|─────────────────────}{b|━━━━━━━}{m|───┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Inbox}
                               {m|│}
 {t| A } archive                   {m|│}
     {m|Last run ended 6d ago}     {m|│}
                               {m|│}
 {t| D } digest                    {m|│}
     {m|Last run ended 6d ago}     {m|│}
                               {m|│}
 {t| H } hello                     {m|│}
     {m|Last run ended 6d ago}     {m|│}
                               {m|│}
 {t| N } nightly-report            {m|│}                                                     {m|◌}
     {f|✗} {m|Last run failed 6d ago}  {m|│}
                               {m|│}                                             {b|Nothing needs you}
                               {m|│}                                  {m|A bot that needs an answer appears here.}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
 {m|Activity read 2m ago}   
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page · }Enter {m|open}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M12 chat-typing

Note: Chat while typing at 140x40: the composer border and its title bright, the caret in the empty row and the placeholder one cell after it, the transcript from the top of the pane.
Orca: Chat: your own message in a bordered bubble of at most 80 percent, the reply plain (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19)

```frame id=M12 name=chat-typing cols=140 rows=40 before=32-chat-typing caret=37,35 light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 }{b|Chat}
{m|───────────────────────────────┬────────────────}{b|━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Chat}  {m|hello · 4 messages}                                    {m|╭─ }{t| H } {b|hello} {m|────────────────────────────────╮}
                               {m|│}                                                             {m|│} {q|● }{b|1 needs you}                              {m|│}
 {t| A } archive                   {m|│}                  {m|╭─ }{b|ada }{m|→ hello  21:02} {m|──────────────────╮}  {m|│}                                            {m|│}
     {m|Last run ended 6d ago}     {m|│}                  {m|│} what changed on main since yesterday? {m|│}  {m|│} {m|Needs you  1}                               {m|│}
                               {m|│}                  {m|╰───────────────────────────────────────╯}  {m|│} {q|● }{b|Ship the release?}                        {m|│}
 {t| D } digest             {m|6d ago} {m|│}                                                             {m|│}   {m|Wants your approval · Alt+2 → inbox}      {m|│}
     {q|●} {m|Which channel?}          {m|│} {m|✓} {b|hello}  {m|21:03}                                              {m|│}                                            {m|│}
                               {m|│}     Three merges: the lint fix, the changelog and the CI    {m|│} {m|This chat}                                  {m|│}
{b|▌}{t| H } {b|hello}              {m|6d ago} {m|│}     cache bump.                                             {m|│} {m|conversation  }hello                        {m|│}
{b|▌}    {q|●} {m|Ship the release?}       {m|│}                                                             {m|│} {m|default bot   }hello                        {m|│}
                               {m|│}              {m|╭─ }{b|ada }{m|→ digest  21:04} {m|─────────────────────╮}  {m|│} {m|messages      }4                            {m|│}
 {t| N } nightly-report            {m|│}              {m|│} @digest summarize the open review threads {m|│}  {m|│} {m|last reply    }digest · 21:04               {m|│}
     {f|✗} {m|Last run failed 6d ago}  {m|│}              {m|╰───────────────────────────────────────────╯}  {m|│} {m|run           }20261125T210410Z-c2a81f3e    {m|│}
                               {m|│}                                                             {m|│} {m|file          }conversations/hello.jsonl    {m|│}
                               {m|│} {m|✓} {b|digest}  {m|21:04}                                             {m|│}                                            {m|│}
                               {m|│}     Two threads wait on you: the release notes and the      {m|│} {m|Last run}                                   {m|│}
                               {m|│}     cache key.                                              {m|│} {m|when          }6d ago  {m|2026-11-25T21:12:04Z} {m|│}
                               {m|│}                                                             {m|│} {m|reason        }awaiting-decision            {m|│}
                               {m|│}                                                             {m|╰────────────────────────────────────────────╯}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│} {q|● }{m|hello asks: }Ship the release? {m|· Alt+2 → inbox}
                               {m|│} {b|╭─ hello} {b|────────────────────────────────────────────────╮}
                               {m|│} {b|│} {b|❯}  {m|Enter sends}                                         {b|│}
                               {m|│} {b|╰────────────────────────────────────────────────────────╯}
 {m|Activity read 2m ago}                                                                                          {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 {m|type message · }Enter {m|send · }↑↓ {m|history · }Bksp {m|delete · }Esc {m|leave · }Ctrl+U {m|clear}
 Ctrl+J {m|new line · }←→ Home End {m|move · }Ctrl+C {m|leave · }Ctrl+D {m|exit}
```

### M13 command-menu

Note: Command menu at 140x40: the docked card in the main pane sized to its one entry, the filter line above the selected entry and the body behind it muted.
Orca: Jump palette: a selected row with an inset ring and key hints at the foot (src/renderer/src/assets/main.css:2267-2285)

```frame id=M13 name=command-menu cols=140 rows=40 before=53-palette-filter caret=39,33 light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}
{m|────────}{b|━━━━━━━━━━}{m|─────────────┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots  4                       │ Activity  2 need you · 1 working · 1 failed       ╭─  H  hello ──────────────────────────────────────────╮}
                               {m|│                                                   │ ● 1 needs you                                        │}
  {m|A  archive                   │ Needs you  2                                      │                                                      │}
     {m|Last run ended 6d ago     │ ❯ ● hello                                 6d ago  │ Needs you  1                                         │}
                               {m|│     Ship the release?                             │ ● Ship the release?                                  │}
  {m|D  digest             6d ago │   ● digest                                6d ago  │   Wants your approval · Alt+2 → inbox                │}
     {m|● Which channel?          │     Which channel?                                │                                                      │}
                               {m|│                                                   │ This run                                             │}
{m|▌ H  hello              6d ago │ Working  1                                        │ state     needs you                                  │}
{m|▌    ● Ship the release?       │   ◑ nightly-report                           now  │ when      6d ago  2026-11-25T21:12:04Z               │}
                               {m|│                                                   │ actor     ada                                        │}
  {m|N  nightly-report        now │ Scheduled  2                                      │ identity  skilled-scratch/hello                      │}
     {m|◑ Working                 │   ◌ digest                                6d ago  │ run       20261125T211204Z-7c1e9a40                  │}
                               {m|│   ◌ nightly-report                        6d ago  │                                                      │}
                               {m|│                                                   │ Activity  1                                          │}
                               {m|│ Done  1                                           │ ✓ Done                                        6d ago │}
                               {m|│   ✓ hello                                 6d ago  ╰──────────────────────────────────────────────────────╯}
                               {m|│}
                               {m|│ Stopped  1}
                               {m|│   ⊘ archive                               6d ago}
                               {m|│}
                               {m|│ Failed  1}
                               {m|│   ✗ nightly-report                        6d ago}
                               {m|│}
                               {m|│ Recurring  2}
                               {m|│   ↻ digest                              every 6h}
                               {m|│   ↻ nightly-report                   daily 02:00}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│ }{b|╭─ Commands} {b|────────────────────────────────────────────────────────────────────────────────────} {m|1 of 1} {b|─╮}
                               {m|│ }{b|│} /run                                                                                                   {b|│}
                               {m|│ }{b|│}                                                                                                        {b|│}
                               {m|│ }{b|│} {b|❯ run      }{m|bots run -- hello}                                                                           {b|│}
                               {m|│ }{b|╰────────────────────────────────────────────────────────────────────────────────────────────────────────╯}
 {m|1 working · read 0s ago}
 ↑↓ {m|select · type to filter · }Bksp {m|delete · }Enter {m|select · }Esc {m|close}
 Ctrl+C {m|close · }Ctrl+D {m|exit}
```

### M14 no-color

Note: Activity at 140x40 in the monochrome look: every mark and the tile draw in bold text, with no colour.
Orca: Status shapes: orange dot, half ring, dashed ring, check, slashed circle (src/renderer/src/components/bots/items/BotItemStatusIcon.tsx:1-4)

```frame id=M14 name=no-color cols=140 rows=40 before=81-no-color caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}
{m|────────}{b|━━━━━━━━━━}{m|─────────────┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Activity}  {m|2 need you · 1 working · 1 failed}       {m|╭─ }{b|[H] hello} {m|──────────────────────────────────────────╮}
                               {m|│}                                                   {m|│} {b|● 1 needs you}                                        {m|│}
 {b|[A]} archive                   {m|│} {m|Needs you}  {m|2}                                      {m|│}                                                      {m|│}
     {m|Last run ended 6d ago}     {m|│} {b|❯} {b|●} {b|hello}                                 {m|6d ago}  {m|│} {m|Needs you  1}                                         {m|│}
                               {m|│}     {m|Ship the release?}                             {m|│} {b|● Ship the release?}                                  {m|│}
 {b|[D]} digest             {m|6d ago} {m|│}   {b|●} digest                                {m|6d ago}  {m|│}   {m|Wants your approval · Alt+2 → inbox}                {m|│}
     {b|●} {m|Which channel?}          {m|│}     {m|Which channel?}                                {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|This run}                                             {m|│}
{b|▌[H]} {b|hello}              {m|6d ago} {m|│} {m|Working}  {m|1}                                        {m|│} {m|state     }needs you                                  {m|│}
{b|▌}    {b|●} {m|Ship the release?}       {m|│}   ◑ nightly-report                           {m|now}  {m|│} {m|when      }6d ago  {m|2026-11-25T21:12:04Z}               {m|│}
                               {m|│}                                                   {m|│} {m|actor     }ada                                        {m|│}
 {b|[N]} nightly-report        {m|now} {m|│} {m|Scheduled}  {m|2}                                      {m|│} {m|identity  }skilled-scratch/hello                      {m|│}
     ◑ {m|Working}                 {m|│}   {m|◌} digest                                {m|6d ago}  {m|│} {m|run       }20261125T211204Z-7c1e9a40                  {m|│}
                               {m|│}   {m|◌} nightly-report                        {m|6d ago}  {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|Activity  1}                                          {m|│}
                               {m|│} {m|Done}  {m|1}                                           {m|│} {m|✓} Done                                        {m|6d ago} {m|│}
                               {m|│}   {m|✓} hello                                 {m|6d ago}  {m|╰──────────────────────────────────────────────────────╯}
                               {m|│}
                               {m|│} {m|Stopped}  {m|1}
                               {m|│}   {m|⊘} archive                               {m|6d ago}
                               {m|│}
                               {m|│} {m|Failed}  {m|1}
                               {m|│}   ✗ nightly-report                        {m|6d ago}
                               {m|│}
                               {m|│} {m|Recurring}  {m|2}
                               {m|│}   {m|↻} digest                              {m|every 6h}
                               {m|│}   {m|↻} nightly-report                   {m|daily 02:00}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
 {m|1 working · read 0s ago}                                                                                       {b|● 2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M15 ascii

Note: Activity at 140x40 in the monochrome ASCII look: every glyph has an ASCII stand-in, so the marks read ! * o + - x r and the borders read + - |.
Orca: Status shapes: orange dot, half ring, dashed ring, check, slashed circle (src/renderer/src/components/bots/items/BotItemStatusIcon.tsx:1-4)

```frame id=M15 name=ascii cols=140 rows=40 before=83-ascii-activity caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}
{m|--------}{b|==========}{m|-------------+------------------------------------------------------------------------------------------------------------}
 {m|Bots}  {m|4}                       {m||} {b|Activity}  {m|2 need you - 1 working - 1 failed}       {m|+- }{b|[H] hello} {m|------------------------------------------+}
                               {m||}                                                   {m||} {b|! 1 needs you}                                        {m||}
 {b|[A]} archive                   {m||} {m|Needs you}  {m|2}                                      {m||}                                                      {m||}
     {m|Last run ended 6d ago}     {m||} {b|>} {b|!} {b|hello}                                 {m|6d ago}  {m||} {m|Needs you  1}                                         {m||}
                               {m||}     {m|Ship the release?}                             {m||} {b|! Ship the release?}                                  {m||}
 {b|[D]} digest             {m|6d ago} {m||}   {b|!} digest                                {m|6d ago}  {m||}   {m|Wants your approval - Alt+2 > inbox}                {m||}
     {b|!} {m|Which channel?}          {m||}     {m|Which channel?}                                {m||}                                                      {m||}
                               {m||}                                                   {m||} {m|This run}                                             {m||}
{b||[H]} {b|hello}              {m|6d ago} {m||} {m|Working}  {m|1}                                        {m||} {m|state     }needs you                                  {m||}
{b||}    {b|!} {m|Ship the release?}       {m||}   * nightly-report                           {m|now}  {m||} {m|when      }6d ago  {m|2026-11-25T21:12:04Z}               {m||}
                               {m||}                                                   {m||} {m|actor     }ada                                        {m||}
 {b|[N]} nightly-report        {m|now} {m||} {m|Scheduled}  {m|2}                                      {m||} {m|identity  }skilled-scratch/hello                      {m||}
     * {m|Working}                 {m||}   {m|o} digest                                {m|6d ago}  {m||} {m|run       }20261125T211204Z-7c1e9a40                  {m||}
                               {m||}   {m|o} nightly-report                        {m|6d ago}  {m||}                                                      {m||}
                               {m||}                                                   {m||} {m|Activity  1}                                          {m||}
                               {m||} {m|Done}  {m|1}                                           {m||} {m|+} Done                                        {m|6d ago} {m||}
                               {m||}   {m|+} hello                                 {m|6d ago}  {m|+------------------------------------------------------+}
                               {m||}
                               {m||} {m|Stopped}  {m|1}
                               {m||}   {m|-} archive                               {m|6d ago}
                               {m||}
                               {m||} {m|Failed}  {m|1}
                               {m||}   x nightly-report                        {m|6d ago}
                               {m||}
                               {m||} {m|Recurring}  {m|2}
                               {m||}   {m|r} digest                              {m|every 6h}
                               {m||}   {m|r} nightly-report                   {m|daily 02:00}
                               {m||}
                               {m||}
                               {m||}
                               {m||}
                               {m||}
                               {m||}
                               {m||}
                               {m||}
 {m|1 working - read 0s ago}                                                                                       {b|! 2 need you }{m|- Alt+2 > inbox}
 Alt+1..4 {m|tabs - }[ ] {m|cycle - }^v jk {m|select - }PgUp/PgDn {m|page}
 {m|/ commands - ? help - Ctrl+C exit - Ctrl+D exit}
```

### M16 floor-24x8-chat

Note: Chat at the 24x8 floor: the caption, the newest line clipped and the bare composer row.
Orca: No matching Orca screen

```frame id=M16 name=floor-24x8-chat cols=24 rows=8 before=80-tight-chat caret=none light=no
 {m|1}  {b|2}  {m|3}  {m|4 }{b|Chat}
{m|──────────}{b|━━━━━━}{m|────────}
 {b|Chat}  {m|hello}
 {m|Two threads wait on y…}
 {m|❯ Enter to type}
   {q|● }{b|2 need you }{m|· Alt+2}
 Alt+1..4 {m|tabs}
 {m|? help · Ctrl+D exit}
```

### M17 help-panel

Note: Help panel at 140x40: the docked card in the main pane, the context name above three label columns and the section names bold, with the body behind it muted.
Orca: Jump palette: a selected row with an inset ring and key hints at the foot (src/renderer/src/assets/main.css:2267-2285)

```frame id=M17 name=help-panel cols=140 rows=40 before=56-help-panel caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}
{m|────────}{b|━━━━━━━━━━}{m|─────────────┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots  4                       │ Activity  2 need you · 1 working · 1 failed       ╭─  H  hello ──────────────────────────────────────────╮}
                               {m|│                                                   │ ● 1 needs you                                        │}
  {m|A  archive                   │ Needs you  2                                      │                                                      │}
     {m|Last run ended 6d ago     │ ❯ ● hello                                 6d ago  │ Needs you  1                                         │}
                               {m|│     Ship the release?                             │ ● Ship the release?                                  │}
  {m|D  digest             6d ago │   ● digest                                6d ago  │   Wants your approval · Alt+2 → inbox                │}
     {m|● Which channel?          │     Which channel?                                │                                                      │}
                               {m|│                                                   │ This run                                             │}
{m|▌ H  hello              6d ago │ Working  1                                        │ state     needs you                                  │}
{m|▌    ● Ship the release?       │   ◑ nightly-report                           now  │ when      6d ago  2026-11-25T21:12:04Z               │}
                               {m|│                                                   │ actor     ada                                        │}
  {m|N  nightly-report        now │ Scheduled  2                                      │ identity  skilled-scratch/hello                      │}
     {m|◑ Working                 │   ◌ digest                                6d ago  │ run       20261125T211204Z-7c1e9a40                  │}
                               {m|│   ◌ nightly-report                        6d ago  │                                                      │}
                               {m|│                                                   │ Activity  1                                          │}
                               {m|│ Done  1                                           │ ✓ Done                                        6d ago │}
                               {m|│   ✓ hello                                 6d ago  ╰──────────────────────────────────────────────────────╯}
                               {m|│}
                               {m|│ Stopped  1}
                               {m|│   ⊘ archive                               6d ago}
                               {m|│}
                               {m|│ Failed  1}
                               {m|│   ✗ nightly-report                        6d ago}
                               {m|│ }{b|╭─ Keys} {b|─────────────────────────────────────────────────────────────────────────────────────────────────╮}
                               {m|│ }{b|│} {b|Activity tab}                                                                                           {b|│}
                               {m|│ }{b|│} Alt+1..4 {m|tabs}           [ ] {m|cycle}               ↑↓ jk {m|select}                                           {b|│}
                               {m|│ }{b|│} PgUp/PgDn {m|page}          / {m|commands}              ? {m|help}                                                 {b|│}
                               {m|│ }{b|│} Ctrl+C {m|exit}             Ctrl+D {m|exit}             Ctrl+P {m|commands}                                        {b|│}
                               {m|│ }{b|│} r {m|refresh}               Ctrl+L {m|redraw}           Ctrl+Z {m|suspend}                                         {b|│}
                               {m|│ }{b|│} Enter {m|open}                                                                                             {b|│}
                               {m|│ }{b|│} {b|Command menu}                                                                                           {b|│}
                               {m|│ }{b|│} ↑↓ {m|select}               {m|type to filter}          Bksp {m|delete}                                            {b|│}
                               {m|│ }{b|│} Enter {m|select}            Esc {m|close}               Enter {m|confirm}                                          {b|│}
                               {m|│ }{b|│} Esc {m|back}                Ctrl+C {m|close}            y {m|run}                                                  {b|│}
                               {m|│ }{b|╰────────────────────────────────────────────────────────────────────────────────────────────────────────╯}
 {m|1 working · read 0s ago}
 ↑↓ {m|scroll · }PgUp/PgDn {m|page · }Esc/? {m|close}
 Ctrl+C {m|close · }Ctrl+D {m|exit}
```

### M18 light-terminal

Note: Activity at 140x40 on a light terminal: the same frame drawn for a light background.
Orca: Identity: monochrome and quiet, colour only for state (docs/STYLEGUIDE.md:5)

```frame id=M18 name=light-terminal cols=140 rows=40 before=05-activity-rows caret=none light=yes
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}
{m|────────}{b|━━━━━━━━━━}{m|─────────────┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Activity}  {m|2 need you · 1 working · 1 failed}       {m|╭─ }{t| H } {b|hello} {m|──────────────────────────────────────────╮}
                               {m|│}                                                   {m|│} {q|● }{b|1 needs you}                                        {m|│}
 {t| A } archive                   {m|│} {m|Needs you}  {m|2}                                      {m|│}                                                      {m|│}
     {m|Last run ended 6d ago}     {m|│} {b|❯} {q|●} {b|hello}                                 {m|6d ago}  {m|│} {m|Needs you  1}                                         {m|│}
                               {m|│}     {m|Ship the release?}                             {m|│} {q|● }{b|Ship the release?}                                  {m|│}
 {t| D } digest             {m|6d ago} {m|│}   {q|●} digest                                {m|6d ago}  {m|│}   {m|Wants your approval · Alt+2 → inbox}                {m|│}
     {q|●} {m|Which channel?}          {m|│}     {m|Which channel?}                                {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|This run}                                             {m|│}
{b|▌}{t| H } {b|hello}              {m|6d ago} {m|│} {m|Working}  {m|1}                                        {m|│} {m|state     }needs you                                  {m|│}
{b|▌}    {q|●} {m|Ship the release?}       {m|│}   {w|◑} nightly-report                           {m|now}  {m|│} {m|when      }6d ago  {m|2026-11-25T21:12:04Z}               {m|│}
                               {m|│}                                                   {m|│} {m|actor     }ada                                        {m|│}
 {t| N } nightly-report        {m|now} {m|│} {m|Scheduled}  {m|2}                                      {m|│} {m|identity  }skilled-scratch/hello                      {m|│}
     {w|◑} {m|Working}                 {m|│}   {m|◌} digest                                {m|6d ago}  {m|│} {m|run       }20261125T211204Z-7c1e9a40                  {m|│}
                               {m|│}   {m|◌} nightly-report                        {m|6d ago}  {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|Activity  1}                                          {m|│}
                               {m|│} {m|Done}  {m|1}                                           {m|│} {m|✓} Done                                        {m|6d ago} {m|│}
                               {m|│}   {m|✓} hello                                 {m|6d ago}  {m|╰──────────────────────────────────────────────────────╯}
                               {m|│}
                               {m|│} {m|Stopped}  {m|1}
                               {m|│}   {m|⊘} archive                               {m|6d ago}
                               {m|│}
                               {m|│} {m|Failed}  {m|1}
                               {m|│}   {f|✗} nightly-report                        {m|6d ago}
                               {m|│}
                               {m|│} {m|Recurring}  {m|2}
                               {m|│}   {m|↻} digest                              {m|every 6h}
                               {m|│}   {m|↻} nightly-report                   {m|daily 02:00}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
 {m|1 working · read 0s ago}                                                                                       {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M19 chat-typing-80x24

Note: Chat while typing at 80x24: no sidebar and no card, so the transcript takes the width and the composer spans it.
Orca: Chat: your own message in a bordered bubble of at most 80 percent, the reply plain (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19)

```frame id=M19 name=chat-typing-80x24 cols=80 rows=24 before=none caret=5,19 light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 }{b|Chat}                   {m|4 bots}
{m|────────────────────────────────────────────────}{b|━━━━━━}{m|──────────────────────────}
 {b|Chat}  {m|hello · 4 messages}


                                      {m|╭─ }{b|ada }{m|→ hello  21:02} {m|──────────────────╮}
                                      {m|│} what changed on main since yesterday? {m|│}
                                      {m|╰───────────────────────────────────────╯}

 {m|✓} {b|hello}  {m|21:03}
     Three merges: the lint fix, the changelog and the CI cache bump.

                                  {m|╭─ }{b|ada }{m|→ digest  21:04} {m|─────────────────────╮}
                                  {m|│} @digest summarize the open review threads {m|│}
                                  {m|╰───────────────────────────────────────────╯}

 {m|✓} {b|digest}  {m|21:04}
     Two threads wait on you: the release notes and the cache key.
 {b|╭─ hello} {b|────────────────────────────────────────────────────────────────────╮}
 {b|│} {b|❯}  {m|Enter sends}                                                             {b|│}
 {b|╰────────────────────────────────────────────────────────────────────────────╯}
 {m|Activity read 2m ago}                              {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 {m|type message · }Enter {m|send · }↑↓ {m|history · }Bksp {m|delete · }Esc {m|leave · }Ctrl+U {m|clear}
 Ctrl+J {m|new line · }←→ Home End {m|move · }Ctrl+C {m|leave · }Ctrl+D {m|exit}
```

### M20 failure-line

Note: Failure line at 140x40: the mark in the failed hue, its words bold and the failed flag at the right of the top bar.
Orca: Load failure: a title and the error (mobile/src/bots/MobileBotActivityTab.tsx:105-112)

```frame id=M20 name=failure-line cols=140 rows=40 before=62-status-failure-line caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}                                                                        {b|status failed}
{m|────────}{b|━━━━━━━━━━}{m|─────────────┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Activity}  {m|2 need you · 1 working · 1 failed}       {m|╭─ }{t| H } {b|hello} {m|──────────────────────────────────────────╮}
                               {m|│}                                                   {m|│} {q|● }{b|1 needs you}                                        {m|│}
 {t| A } archive                   {m|│} {m|Needs you}  {m|2}                                      {m|│}                                                      {m|│}
     {m|Last run ended 6d ago}     {m|│} {b|❯} {q|●} {b|hello}                                 {m|6d ago}  {m|│} {m|Needs you  1}                                         {m|│}
                               {m|│}     {m|Ship the release?}                             {m|│} {q|● }{b|Ship the release?}                                  {m|│}
 {t| D } digest             {m|6d ago} {m|│}   {q|●} digest                                {m|6d ago}  {m|│}   {m|Wants your approval · Alt+2 → inbox}                {m|│}
     {q|●} {m|Which channel?}          {m|│}     {m|Which channel?}                                {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|This run}                                             {m|│}
{b|▌}{t| H } {b|hello}              {m|6d ago} {m|│} {m|Working}  {m|1}                                        {m|│} {m|state     }needs you                                  {m|│}
{b|▌}    {q|●} {m|Ship the release?}       {m|│}   {w|◑} nightly-report                           {m|now}  {m|│} {m|when      }6d ago  {m|2026-11-25T21:12:04Z}               {m|│}
                               {m|│}                                                   {m|│} {m|actor     }ada                                        {m|│}
 {t| N } nightly-report        {m|now} {m|│} {m|Scheduled}  {m|2}                                      {m|│} {m|identity  }skilled-scratch/hello                      {m|│}
     {w|◑} {m|Working}                 {m|│}   {m|◌} digest                                {m|6d ago}  {m|│} {m|run       }20261125T211204Z-7c1e9a40                  {m|│}
                               {m|│}   {m|◌} nightly-report                        {m|6d ago}  {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|Activity  1}                                          {m|│}
                               {m|│} {m|Done}  {m|1}                                           {m|│} {m|✓} Done                                        {m|6d ago} {m|│}
                               {m|│}   {m|✓} hello                                 {m|6d ago}  {m|╰──────────────────────────────────────────────────────╯}
                               {m|│}
                               {m|│} {m|Stopped}  {m|1}
                               {m|│}   {m|⊘} archive                               {m|6d ago}
                               {m|│}
                               {m|│} {m|Failed}  {m|1}
                               {m|│}   {f|✗} nightly-report                        {m|6d ago}
                               {m|│}
                               {m|│} {m|Recurring}  {m|2}
                               {m|│}   {m|↻} digest                              {m|every 6h}
                               {m|│}   {m|↻} nightly-report                   {m|daily 02:00}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
 {f|✗ }{b|bots: status --json exited 1: index locked}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M21 warning-flag

Note: Warning flag at 140x40: the listener flag takes the right of the top bar in place of the index info.
Orca: Tabs: a foreground line marks the active tab (docs/reference/plugin-theme-tokens.md:56)

```frame id=M21 name=warning-flag cols=140 rows=40 before=20-header-listener-down caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}                                                              {b|listener down: telegram}
{m|────────}{b|━━━━━━━━━━}{m|─────────────┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Activity}  {m|2 need you · 1 working · 1 failed}       {m|╭─ }{t| H } {b|hello} {m|──────────────────────────────────────────╮}
                               {m|│}                                                   {m|│} {q|● }{b|1 needs you}                                        {m|│}
 {t| A } archive                   {m|│} {m|Needs you}  {m|2}                                      {m|│}                                                      {m|│}
     {m|Last run ended 6d ago}     {m|│} {b|❯} {q|●} {b|hello}                                 {m|6d ago}  {m|│} {m|Needs you  1}                                         {m|│}
                               {m|│}     {m|Ship the release?}                             {m|│} {q|● }{b|Ship the release?}                                  {m|│}
 {t| D } digest             {m|6d ago} {m|│}   {q|●} digest                                {m|6d ago}  {m|│}   {m|Wants your approval · Alt+2 → inbox}                {m|│}
     {q|●} {m|Which channel?}          {m|│}     {m|Which channel?}                                {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|This run}                                             {m|│}
{b|▌}{t| H } {b|hello}              {m|6d ago} {m|│} {m|Working}  {m|1}                                        {m|│} {m|state     }needs you                                  {m|│}
{b|▌}    {q|●} {m|Ship the release?}       {m|│}   {w|◑} nightly-report                           {m|now}  {m|│} {m|when      }6d ago  {m|2026-11-25T21:12:04Z}               {m|│}
                               {m|│}                                                   {m|│} {m|actor     }ada                                        {m|│}
 {t| N } nightly-report        {m|now} {m|│} {m|Scheduled}  {m|2}                                      {m|│} {m|identity  }skilled-scratch/hello                      {m|│}
     {w|◑} {m|Working}                 {m|│}   {m|◌} digest                                {m|6d ago}  {m|│} {m|run       }20261125T211204Z-7c1e9a40                  {m|│}
                               {m|│}   {m|◌} nightly-report                        {m|6d ago}  {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|Activity  1}                                          {m|│}
                               {m|│} {m|Done}  {m|1}                                           {m|│} {m|✓} Done                                        {m|6d ago} {m|│}
                               {m|│}   {m|✓} hello                                 {m|6d ago}  {m|╰──────────────────────────────────────────────────────╯}
                               {m|│}
                               {m|│} {m|Stopped}  {m|1}
                               {m|│}   {m|⊘} archive                               {m|6d ago}
                               {m|│}
                               {m|│} {m|Failed}  {m|1}
                               {m|│}   {f|✗} nightly-report                        {m|6d ago}
                               {m|│}
                               {m|│} {m|Recurring}  {m|2}
                               {m|│}   {m|↻} digest                              {m|every 6h}
                               {m|│}   {m|↻} nightly-report                   {m|daily 02:00}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
 {m|1 working · read 0s ago}                                                                                       {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M22 stale

Note: Stale at 140x40: the stale word in bold on the caption, the rows kept and the failure line under them.
Orca: Activity section: muted heading with its count, then icon, title, age at the right and a second line (src/renderer/src/components/bots/ActivitySection.tsx:30-50 and ActivityRowButton.tsx:18-60)

```frame id=M22 name=stale cols=140 rows=40 before=03-activity-stale caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}
{m|────────}{b|━━━━━━━━━━}{m|─────────────┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Activity}  {b|stale 0s}                                {m|╭─ }{t| H } {b|hello} {m|──────────────────────────────────────────╮}
                               {m|│}                                                   {m|│} {q|● }{b|1 needs you}                                        {m|│}
 {t| A } archive                   {m|│} {m|Needs you}  {m|2}                                      {m|│}                                                      {m|│}
     {m|Last run ended 6d ago}     {m|│} {b|❯} {q|●} {b|hello}                                 {m|6d ago}  {m|│} {m|Needs you  1}                                         {m|│}
                               {m|│}     {m|Ship the release?}                             {m|│} {q|● }{b|Ship the release?}                                  {m|│}
 {t| D } digest             {m|6d ago} {m|│}   {q|●} digest                                {m|6d ago}  {m|│}   {m|Wants your approval · Alt+2 → inbox}                {m|│}
     {q|●} {m|Which channel?}          {m|│}     {m|Which channel?}                                {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|This run}                                             {m|│}
{b|▌}{t| H } {b|hello}              {m|6d ago} {m|│} {m|Working}  {m|1}                                        {m|│} {m|state     }needs you                                  {m|│}
{b|▌}    {q|●} {m|Ship the release?}       {m|│}   {w|◑} nightly-report                           {m|now}  {m|│} {m|when      }6d ago  {m|2026-11-25T21:12:04Z}               {m|│}
                               {m|│}                                                   {m|│} {m|actor     }ada                                        {m|│}
 {t| N } nightly-report        {m|now} {m|│} {m|Scheduled}  {m|2}                                      {m|│} {m|identity  }skilled-scratch/hello                      {m|│}
     {w|◑} {m|Working}                 {m|│}   {m|◌} digest                                {m|6d ago}  {m|│} {m|run       }20261125T211204Z-7c1e9a40                  {m|│}
                               {m|│}   {m|◌} nightly-report                        {m|6d ago}  {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|Activity  1}                                          {m|│}
                               {m|│} {m|Done}  {m|1}                                           {m|│} {m|✓} Done                                        {m|6d ago} {m|│}
                               {m|│}   {m|✓} hello                                 {m|6d ago}  {m|╰──────────────────────────────────────────────────────╯}
                               {m|│}
                               {m|│} {m|Stopped}  {m|1}
                               {m|│}   {m|⊘} archive                               {m|6d ago}
                               {m|│}
                               {m|│} {m|Failed}  {m|1}
                               {m|│}   {f|✗} nightly-report                        {m|6d ago}
                               {m|│}
                               {m|│} {m|Recurring}  {m|2}
                               {m|│}   {m|↻} digest                              {m|every 6h}
                               {m|│}   {m|↻} nightly-report                   {m|daily 02:00}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
 {f|✗ }{b|bots: activity --json exited 1: index locked}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M23 loading

Note: Loading at 140x40: the caption alone, the loading line in text and the command muted, with no card. No Activity read has landed yet, so the status row gives no working count and the sidebar no working line.
Orca: Loading line (mobile/src/bots/MobileBotActivityTab.tsx:114)

```frame id=M23 name=loading cols=140 rows=40 before=01-activity-loading caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}
{m|────────}{b|━━━━━━━━━━}{m|─────────────┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Activity}
                               {m|│}
 {t| A } archive                   {m|│}     Loading activity…  {m|bots activity --json}
     {m|Last run ended 6d ago}     {m|│}
                               {m|│}
 {t| D } digest             {m|6d ago} {m|│}
     {q|●} {m|Which channel?}          {m|│}
                               {m|│}
 {t| H } hello              {m|6d ago} {m|│}
     {q|●} {m|Ship the release?}       {m|│}
                               {m|│}
 {t| N } nightly-report            {m|│}
     {f|✗} {m|Last run failed 6d ago}  {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                                                                                                               {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M24 overlay-selected

Note: Question overlay at 140x40: the docked card in the main pane with the first option selected in bold and the inbox behind it muted.
Orca: Approval card: one card per ask, a title, the request and the replies as rows of one group (mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-44)

```frame id=M24 name=overlay-selected cols=140 rows=40 before=41-overlay-question caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox (2)}   {m|3 Routines}   {m|4 Chat}
{m|─────────────────────}{b|━━━━━━━━━━}{m|┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots  4                       │ Inbox  2 need you · 1 expired}
                               {m|│}
  {m|A  archive                   │ Permission needed  1}
     {m|Last run ended 6d ago     │   ● Ship the release?                     6d ago}
                               {m|│      H  hello}
{m|▌ D  digest             6d ago │}
{m|▌    ● Which channel?          │ Waiting for you  1}
                               {m|│ ❯ ● Which channel?                        6d ago}
  {m|H  hello              6d ago │      D  digest}
     {m|● Ship the release?       │}
                               {m|│ Expired  1}
  {m|N  nightly-report            │     Delete the old runs?                  6d ago}
     {m|✗ Last run failed 6d ago  │     archive}
                               {m|│}
                               {m|│     Expired items stay listed and cannot be}
                               {m|│     answered.}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│ }{b|╭─ Question} {b|─────────────────────────────────────────────────────────────────────────────────────────────╮}
                               {m|│ }{b|│} {t| D } {m|digest · open · 6d ago}                                                                             {b|│}
                               {m|│ }{b|│}                                                                                                        {b|│}
                               {m|│ }{b|│} {b|Which channel?}                                                                                         {b|│}
                               {m|│ }{b|│}                                                                                                        {b|│}
                               {m|│ }{b|│} {b|❯ }{m|1. }{b|email}                                                                                             {b|│}
                               {m|│ }{b|│}   {m|2. }chat                                                                                              {b|│}
                               {m|│ }{b|│}   {m|3. }Deny                                                                                              {b|│}
                               {m|│ }{b|│}   {m|4. }Type an answer…                                                                                   {b|│}
                               {m|│ }{b|│}                                                                                                        {b|│}
                               {m|│ }{b|│} {m|status   ready}                                                                                         {b|│}
                               {m|│ }{b|╰────────────────────────────────────────────────────────────────────────────────────────────────────────╯}
 {m|Activity read 2m ago}
 ↑↓ {m|move · }1-9 {m|pick · }t {m|type · }n {m|deny · }Esc {m|close}
 Enter {m|pick · }PgUp/PgDn {m|page · }Ctrl+C {m|close · }Ctrl+D {m|exit}
```

### M25 bot-page

Note: The bot page of digest at 140x40: the Scheduled row selected in the list and digest marked in the sidebar. The card shows its needs item, its run fields and its one upcoming routine.
Orca: Bot panel: picture, name and its now line, then Needs you, Activity and Upcoming (src/renderer/src/components/bots/BotPanelHeader.tsx:54-85 and BotUpcomingSection.tsx:1-4)

```frame id=M25 name=bot-page cols=140 rows=40 before=05-activity-rows caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}
{m|────────}{b|━━━━━━━━━━}{m|─────────────┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Activity}  {m|2 need you · 1 working · 1 failed}       {m|╭─ }{t| D } {b|digest} {m|─────────────────────────────────────────╮}
                               {m|│}                                                   {m|│} {q|● }{b|1 needs you}                                        {m|│}
 {t| A } archive                   {m|│} {m|Needs you}  {m|2}                                      {m|│}                                                      {m|│}
     {m|Last run ended 6d ago}     {m|│}   {q|●} hello                                 {m|6d ago}  {m|│} {m|Needs you  1}                                         {m|│}
                               {m|│}     {m|Ship the release?}                             {m|│} {q|● }{b|Which channel?}                                     {m|│}
{b|▌}{t| D } {b|digest}             {m|6d ago} {m|│}   {q|●} digest                                {m|6d ago}  {m|│}   {m|Waiting for your answer · Alt+2 → inbox}            {m|│}
{b|▌}    {q|●} {m|Which channel?}          {m|│}     {m|Which channel?}                                {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|This row}                                             {m|│}
 {t| H } hello              {m|6d ago} {m|│} {m|Working}  {m|1}                                        {m|│} {m|state     }scheduled                                  {m|│}
     {q|●} {m|Ship the release?}       {m|│}   {w|◑} nightly-report                           {m|now}  {m|│} {m|when      }6d ago                                     {m|│}
                               {m|│}                                                   {m|│} {m|starts    }every 6h                                   {m|│}
 {t| N } nightly-report        {m|now} {m|│} {m|Scheduled}  {m|2}                                      {m|│} {m|actor     }ada                                        {m|│}
     {w|◑} {m|Working}                 {m|│} {b|❯} {m|◌} {b|digest}                                {m|6d ago}  {m|│} {m|identity  }skilled-scratch/hello                      {m|│}
                               {m|│}   {m|◌} nightly-report                        {m|6d ago}  {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|Upcoming  1}                                          {m|│}
                               {m|│} {m|Done}  {m|1}                                           {m|│} {m|↻ }Every 6h                                           {m|│}
                               {m|│}   {m|✓} hello                                 {m|6d ago}  {m|╰──────────────────────────────────────────────────────╯}
                               {m|│}
                               {m|│} {m|Stopped}  {m|1}
                               {m|│}   {m|⊘} archive                               {m|6d ago}
                               {m|│}
                               {m|│} {m|Failed}  {m|1}
                               {m|│}   {f|✗} nightly-report                        {m|6d ago}
                               {m|│}
                               {m|│} {m|Recurring}  {m|2}
                               {m|│}   {m|↻} digest                              {m|every 6h}
                               {m|│}   {m|↻} nightly-report                   {m|daily 02:00}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
 {m|1 working · read 0s ago}                                                                                       {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M26 chat-working

Note: Chat while a reply is working at 140x40: the working line under the last bubble and the caption counting five messages. The chat's own reply is the one thing this tab knows is working. The composer stays open, so the footer drops Enter send while the reply is out.
Orca: Chat: your own message in a bordered bubble of at most 80 percent, the reply plain (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19)

```frame id=M26 name=chat-working cols=140 rows=40 before=34-chat-working caret=37,35 light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 }{b|Chat}
{m|───────────────────────────────┬────────────────}{b|━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Chat}  {m|5 messages · working}                                  {m|╭─ }{t| H } {b|hello} {m|────────────────────────────────╮}
                               {m|│}                                                             {m|│} {q|● }{b|1 needs you}                              {m|│}
 {t| A } archive                   {m|│}                  {m|╭─ }{b|ada }{m|→ hello  21:02} {m|──────────────────╮}  {m|│}                                            {m|│}
     {m|Last run ended 6d ago}     {m|│}                  {m|│} what changed on main since yesterday? {m|│}  {m|│} {m|Needs you  1}                               {m|│}
                               {m|│}                  {m|╰───────────────────────────────────────╯}  {m|│} {q|● }{b|Ship the release?}                        {m|│}
 {t| D } digest             {m|6d ago} {m|│}                                                             {m|│}   {m|Wants your approval · Alt+2 → inbox}      {m|│}
     {q|●} {m|Which channel?}          {m|│} {m|✓} {b|hello}  {m|21:03}                                              {m|│}                                            {m|│}
                               {m|│}     Three merges: the lint fix, the changelog and the CI    {m|│} {m|This chat}                                  {m|│}
{b|▌}{t| H } {b|hello}              {m|6d ago} {m|│}     cache bump.                                             {m|│} {m|conversation  }hello                        {m|│}
{b|▌}    {q|●} {m|Ship the release?}       {m|│}                                                             {m|│} {m|default bot   }hello                        {m|│}
                               {m|│}              {m|╭─ }{b|ada }{m|→ digest  21:04} {m|─────────────────────╮}  {m|│} {m|messages      }5                            {m|│}
 {t| N } nightly-report            {m|│}              {m|│} @digest summarize the open review threads {m|│}  {m|│} {m|sending       }to hello, since 21:12        {m|│}
     {f|✗} {m|Last run failed 6d ago}  {m|│}              {m|╰───────────────────────────────────────────╯}  {m|│} {m|file          }conversations/hello.jsonl    {m|│}
                               {m|│}                                                             {m|│}                                            {m|│}
                               {m|│} {m|✓} {b|digest}  {m|21:04}                                             {m|│} {m|Last run}                                   {m|│}
                               {m|│}     Two threads wait on you: the release notes and the      {m|│} {m|when          }6d ago  {m|2026-11-25T21:12:04Z} {m|│}
                               {m|│}     cache key.                                              {m|│} {m|reason        }awaiting-decision            {m|│}
                               {m|│}                                                             {m|╰────────────────────────────────────────────╯}
                               {m|│}                                  {m|╭─ }{b|ada }{m|→ hello  21:12} {m|──╮}
                               {m|│}                                  {m|│} is the release ready? {m|│}
                               {m|│}                                  {m|╰───────────────────────╯}
                               {m|│}
                               {m|│} {w|◑} {b|hello}  {m|working… 0s}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│} {q|● }{m|hello asks: }Ship the release? {m|· Alt+2 → inbox}
                               {m|│} {b|╭─ hello} {b|────────────────────────────────────────────────╮}
                               {m|│} {b|│} {b|❯}                                                      {b|│}
                               {m|│} {b|╰────────────────────────────────────────────────────────╯}
 {m|Activity read 2m ago}                                                                                          {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 {m|type message · }↑↓ {m|history · }Bksp {m|delete · }Esc {m|leave · }Ctrl+U {m|clear}
 Ctrl+J {m|new line · }←→ Home End {m|move · }Ctrl+C {m|leave · }Ctrl+D {m|exit}
```

### M27 routines-empty

Note: Empty Routines at 140x40: the centred title and the two sentence lines that say what a routine is.
Orca: No matching Orca screen

```frame id=M27 name=routines-empty cols=140 rows=40 before=14-routines-empty caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox }{b|(2)}   {m|3 }{b|Routines}   {m|4 Chat}
{m|───────────────────────────────┬───}{b|━━━━━━━━━━}{m|───────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Routines}
                               {m|│}
 {t| A } archive                   {m|│}
     {m|Last run ended 6d ago}     {m|│}
                               {m|│}
 {t| D } digest             {m|6d ago} {m|│}
     {q|●} {m|Which channel?}          {m|│}
                               {m|│}
 {t| H } hello              {m|6d ago} {m|│}
     {q|●} {m|Ship the release?}       {m|│}
                               {m|│}
 {t| N } nightly-report            {m|│}                                                     {m|◌}
     {f|✗} {m|Last run failed 6d ago}  {m|│}
                               {m|│}                                               {b|No routine yet}
                               {m|│}                        {m|A routine is the four-part block in a BOT.md: what it does,}
                               {m|│}                       {m|when it starts, whether it acts or tells, and when it is done.}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
 {m|Activity read 2m ago}                                                                                          {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M28 activity-empty-100

Note: Empty Activity at 100x30: the same centred state in the narrower pane, with every bot of the compact bots block under it, since all four fit.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70). Avatar tile: the initial on sky blue when a bot has no picture (src/shared/bots/bot-avatar-fallback.ts:11-13 and bot-avatar-color.ts:6)

```frame id=M28 name=activity-empty-100 cols=100 rows=30 before=none caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}                                       {m|4 bots}
{m|────────}{b|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────}
 {b|Activity}





                                                 {m|◌}

                                            {b|No items yet}
                      {m|When a bot takes on something for you, it shows up here}
                         {m|with what it is doing and what it needs from you.}

                         {m|Bots  4}
                         {t| A } archive                  {m|Last run ended 6d ago}
                         {t| D } digest                        {q|● }{m|Which channel?}
                         {t| H } hello                      {q|● }{m|Ship the release?}
                         {t| N } nightly-report        {f|✗ }{m|Last run failed 6d ago}








 {m|0 working · read 0s ago}                                               {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M29 first-run-mascot

Note: DECLINED: the first-run card with the A1 mascot at its right, centred over the four tabs. The operator left the mascot out on 2026-12-02, so this frame is a record and nothing builds it.
Orca: First bot card: three mascots, Your AI teammate and one button (src/renderer/src/components/bots/SidebarBotsEmptyState.tsx:39-57)

```frame id=M29 name=first-run-mascot cols=140 rows=40 before=16-first-run caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox}   {m|3 Routines}   {m|4 Chat}                                                                                   {m|0 bots}
{m|────────}{b|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}








                          {m|╭─ }{b|Your AI teammate} {m|───────────────────────────────────────────────────────────────────╮}
                          {m|│} {b|No bot in this repository yet.}                                                       {m|│}
                          {m|│}                                                                    {#b3dbf4/#b0d8f1|▀}{#b1d9f2/#b9e2fb|▀}{#b3dbf4/#b6def6|▀}{#bee7ff/#81a1b7|▀}{#bde6ff/#4e667b|▀}{#b0d7f0/#364b61|▀}{#a7cde5/#2e4258|▀}{#abd1e9/#30445a|▀}{#b8e1f9/#3f566c|▀}{#bfe9ff/#6e8ba0|▀}{#b4ddf6/#b0d7ee|▀}{#b1d9f2/#b9e2fb|▀}{#b3dbf4/#b1d9f2|▀}{#b3dbf4/#b3dbf4|▀▀▀}  {m|│}
                          {m|│} {m|✓}  bots CLI       {m|answered the status read}                         {#bde7ff/#8caec3|▀}{#9abdd4/#203348|▀}{#384d62/#1e334d|▀}{#192b43/#2f4661|▀}{#20364f/#2e4660|▀}{#283f59/#2c435d|▀}{#2a415c/#2c435d|▀}{#283f5a/#2a425c|▀}{#213752/#2a415c|▀}{#162942/#2a435e|▀}{#2f4458/#152a45|▀}{#9dc1d7/#1d3045|▀}{#bbe4fc/#a4cae2|▀}{#b1d8f2/#b7e0f8|▀}{#b3dbf4/#b2daf3|▀}{#b3dbf4/#b3dbf4|▀}  {m|│}
                          {m|│} {m|◌}  status index   {m|not built yet}                                    {#203248/#223852|▀}{#223953/#223a55|▀}{#2b435d/#1e344d|▀}{#1e3754/#4c5b68|▀}{#213957/#465563|▀}{#2b425d/#1b324e|▀}{#29405b/#28405a|▀}{#283f5a/#2b415a|▀}{#283f5a/#243b57|▀}{#20364f/#3a4b5c|▀}{#b3b3a9/#fdf2d8|▀}{#b5b0a1/#fffff3|▀}{#4f6577/#82827e|▀}{#bbe5fc/#83a8c3|▀}{#b2d9f2/#bee7fe|▀}{#b3dbf4/#b1d9f2|▀}  {m|│}
                          {m|│}                   {m|run  }{b|bots status --rebuild}                       {#1f3753/#0e2746|▀}{#2b3e54/#979995|▀}{#bfbdaf/#ffffec|▀}{#fff8de/#fbf4dd|▀}{#ffffe4/#c5c3b8|▀}{#a4a49c/#e6e3d0|▀}{#162d48/#abaca3|▀}{#1e3653/#4b5966|▀}{#0d2848/#57626b|▀}{#56626c/#d2cebe|▀}{#d4cfc0/#e1dcca|▀}{#536373/#1d324a|▀}{#b6b0a2/#dfdac9|▀}{#596f80/#aba99e|▀}{#bae5fd/#8eb4ce|▀}{#b1d9f2/#bce4fd|▀}  {m|│}
                          {m|│} {m|◌}  bot            {m|none installed}                                   {#0b2342/#172d48|▀}{#a1a19b/#283b51|▀}{#ffffea/#ccc9b9|▀}{#fdf4db/#fffee8|▀}{#2f4258/#a3a6a1|▀}{#465667/#a2a49f|▀}{#ffffef/#fcf8e1|▀}{#e5dec9/#f8efd8|▀}{#6d7478/#f3ead4|▀}{#e1dbc9/#fff5dc|▀}{#fffce3/#fef3dc|▀}{#f2e9d4/#fef3db|▀}{#fffee5/#ffffeb|▀}{#d1c8b5/#b9b3a4|▀}{#7491a6/#7494ac|▀}{#bfe9ff/#bfe8fd|▀}  {m|│}
                          {m|│}                   {m|run  }{b|/bots:create  }{m|to write the first one}        {#192d47/#192e49|▀}{#172d47/#172d48|▀}{#d9d2c0/#bfbaac|▀}{#fffbe3/#fffde1|▀}{#fffbe1/#fffbe1|▀}{#ffffe4/#fcf3db|▀}{#fef3db/#fef4dc|▀}{#fff5dd/#fef4dc|▀}{#fff6de/#fef4dc|▀}{#fef4dc/#fef4dc|▀}{#fdf3db/#fdf4dc|▀}{#fcf5de/#fdf7de|▀}{#f4efd9/#545e68|▀}{#444d54/#092341|▀}{#86a9c2/#24384d|▀}{#c2ecff/#8daec4|▀}  {m|│}
                          {m|│}                                                                    {#192c46/#122945|▀}{#142a44/#1c3a5f|▀}{#213853/#1e4068|▀}{#42586d/#103663|▀}{#8e9391/#142a46|▀}{#f9f3db/#eee2ca|▀}{#fdf4dc/#fff9e0|▀}{#fdf4dc/#fff4da|▀}{#fef4dc/#fff5db|▀▀}{#fbf2db/#fcf1d9|▀}{#fefce3/#ffffe7|▀}{#656f76/#a7a69c|▀}{#0d294a/#000e27|▀}{#1b3450/#0d213a|▀}{#24384d/#06162b|▀}  {m|│}
                          {m|│} {b|bots setup }{m|sets up this repository and its first bot.}              {#2f5074/#abd3ed|▀}{#315379/#abd2ec|▀}{#33557a/#abd3ed|▀}{#25466c/#aad1ea|▀}{#7e878b/#bbdff5|▀}{#f7f9e5/#b7ddf4|▀}{#f4f0dd/#b7dcf2|▀}{#f6f1de/#b7dcf3|▀▀▀}{#f3efdc/#b7dcf3|▀}{#f7fbeb/#b7ddf4|▀}{#989b96/#add3eb|▀}{#42596f/#b3dcf6|▀}{#678294/#c2ecff|▀}{#6b879c/#bfe9ff|▀}  {m|│}
                          {m|╰──────────────────────────────────────────────────────────────────────────────────────╯}

                            {m|The tabs fill in once a bot is installed.}

                            {m|1}  Activity   {m|A run appears here once a bot has run.}
                            {m|2}  Inbox      {m|A bot that needs an answer appears here.}
                            {m|3}  Routines   {m|What a bot does, when it starts and when it is done.}
                            {m|4}  Chat       {m|Write to a bot and read its reply.}









 {m|0 working · read 0s ago}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M30 floor-24x8-approval

Note: Approval at the 24x8 floor: under 6 body rows the panel drops its border and its blank rows so that the question and the options show.
Orca: Approval card: one card per ask, a title, the request and the replies as rows of one group (mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-44)

```frame id=M30 name=floor-24x8-approval cols=24 rows=8 before=none caret=none light=no
 {m|1}  {m|2 }{b|Inbox (2)}  {m|3}  {m|4}
{m|────}{b|━━━━━━━━━━━}{m|─────────}
 {b|Ship the release?}
 {b|❯ 1. Approve once}
 {m|↓2  status   ready}
 {m|Activity read 2m ago}
 n {m|deny · }Esc {m|close}
 Ctrl+D {m|exit}
```

### M31 inbox-100

Note: Inbox at 100x30: no sidebar, the list in 50 columns with the approval selected and its card beside it in 46.
Orca: Needs you group: approvals first, then questions, a glyph and the ask on one line (src/renderer/src/components/bots/BotNeedsYouSection.tsx:1-3 and BotNeedRow.tsx:63-180)

```frame id=M31 name=inbox-100 cols=100 rows=30 before=none caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox (2)}   {m|3 Routines}   {m|4 Chat}                                       {m|4 bots}
{m|─────────────────────}{b|━━━━━━━━━━━}{m|────────────────────────────────────────────────────────────────────}
 {b|Inbox}  {m|2 need you · 1 expired}                       {m|╭─ }{t| H } {b|hello} {m|────────────────────────────────╮}
                                                     {m|│} {m|Wants your approval}                        {m|│}
 {m|Permission needed}  {m|1}                                {m|│}                                            {m|│}
 {b|❯} {q|●} {b|Ship the release?}                      {m|6d ago}   {m|│} {b|Ship the release?}                          {m|│}
     {t| H } {m|hello}                                       {m|│}                                            {m|│}
                                                     {m|│} {m|kind      }decision                         {m|│}
 {m|Waiting for you}  {m|1}                                  {m|│} {m|asked     }6d ago  {m|2026-11-25T21:12:04Z}     {m|│}
   {q|●} Which channel?                         {m|6d ago}   {m|│} {m|expires   }2026-11-26T21:12:04Z             {m|│}
     {t| D } {m|digest}                                      {m|│} {m|item      }20261125T211204Z-7c1e9a40        {m|│}
                                                     {m|│}                                            {m|│}
 {m|Expired}  {m|1}                                          {m|│} Enter {m|answers it.}                          {m|│}
     {m|Delete the old runs?}                   {m|6d ago}   {m|╰────────────────────────────────────────────╯}
     {m|archive}

     {m|Expired items stay listed and cannot be}
     {m|answered.}









 {m|Activity read 2m ago}   
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page · }Enter {m|open}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M32 colour-256

Note: Activity at 140x40 in the 256-colour look: the state marks and the tile use the 256-colour tier.
Orca: Identity: monochrome and quiet, colour only for state (docs/STYLEGUIDE.md:5)

```frame id=M32 name=colour-256 cols=140 rows=40 before=05-activity-rows caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}
{m|────────}{b|━━━━━━━━━━}{m|─────────────┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Activity}  {m|2 need you · 1 working · 1 failed}       {m|╭─ }{t5| H } {b|hello} {m|──────────────────────────────────────────╮}
                               {m|│}                                                   {m|│} {q5|● }{b|1 needs you}                                        {m|│}
 {t5| A } archive                   {m|│} {m|Needs you}  {m|2}                                      {m|│}                                                      {m|│}
     {m|Last run ended 6d ago}     {m|│} {b|❯} {q5|●} {b|hello}                                 {m|6d ago}  {m|│} {m|Needs you  1}                                         {m|│}
                               {m|│}     {m|Ship the release?}                             {m|│} {q5|● }{b|Ship the release?}                                  {m|│}
 {t5| D } digest             {m|6d ago} {m|│}   {q5|●} digest                                {m|6d ago}  {m|│}   {m|Wants your approval · Alt+2 → inbox}                {m|│}
     {q5|●} {m|Which channel?}          {m|│}     {m|Which channel?}                                {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|This run}                                             {m|│}
{b|▌}{t5| H } {b|hello}              {m|6d ago} {m|│} {m|Working}  {m|1}                                        {m|│} {m|state     }needs you                                  {m|│}
{b|▌}    {q5|●} {m|Ship the release?}       {m|│}   {w5|◑} nightly-report                           {m|now}  {m|│} {m|when      }6d ago  {m|2026-11-25T21:12:04Z}               {m|│}
                               {m|│}                                                   {m|│} {m|actor     }ada                                        {m|│}
 {t5| N } nightly-report        {m|now} {m|│} {m|Scheduled}  {m|2}                                      {m|│} {m|identity  }skilled-scratch/hello                      {m|│}
     {w5|◑} {m|Working}                 {m|│}   {m|◌} digest                                {m|6d ago}  {m|│} {m|run       }20261125T211204Z-7c1e9a40                  {m|│}
                               {m|│}   {m|◌} nightly-report                        {m|6d ago}  {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|Activity  1}                                          {m|│}
                               {m|│} {m|Done}  {m|1}                                           {m|│} {m|✓} Done                                        {m|6d ago} {m|│}
                               {m|│}   {m|✓} hello                                 {m|6d ago}  {m|╰──────────────────────────────────────────────────────╯}
                               {m|│}
                               {m|│} {m|Stopped}  {m|1}
                               {m|│}   {m|⊘} archive                               {m|6d ago}
                               {m|│}
                               {m|│} {m|Failed}  {m|1}
                               {m|│}   {f5|✗} nightly-report                        {m|6d ago}
                               {m|│}
                               {m|│} {m|Recurring}  {m|2}
                               {m|│}   {m|↻} digest                              {m|every 6h}
                               {m|│}   {m|↻} nightly-report                   {m|daily 02:00}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
 {m|1 working · read 0s ago}                                                                                       {q5|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M33 no-sidebar

Note: WEIGHED: the list and the card without a sidebar at 140x40, the list at 76 columns and the card at 58. The layout was weighed against the sidebar and not chosen.
Orca: Activity section: muted heading with its count, then icon, title, age at the right and a second line (src/renderer/src/components/bots/ActivitySection.tsx:30-50 and ActivityRowButton.tsx:18-60)

```frame id=M33 name=no-sidebar cols=140 rows=40 before=05-activity-rows caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}                                                                               {m|4 bots}
{m|────────}{b|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {b|Activity}  {m|2 need you · 1 working · 1 failed}                                     {m|╭─ }{t| H } {b|hello} {m|────────────────────────────────────────────╮}
                                                                                 {m|│} {q|● }{b|1 needs you}                                          {m|│}
 {m|Needs you}  {m|2}                                                                    {m|│}                                                        {m|│}
 {b|❯} {q|●} {b|hello}                                                             {m|6d ago}    {m|│} {m|Needs you  1}                                           {m|│}
     {m|Ship the release?}                                                           {m|│} {q|● }{b|Ship the release?}                                    {m|│}
   {q|●} digest                                                            {m|6d ago}    {m|│}   {m|Wants your approval · Alt+2 → inbox}                  {m|│}
     {m|Which channel?}                                                              {m|│}                                                        {m|│}
                                                                                 {m|│} {m|This run}                                               {m|│}
 {m|Working}  {m|1}                                                                      {m|│} {m|state     }needs you                                    {m|│}
   {w|◑} nightly-report                                                       {m|now}    {m|│} {m|when      }6d ago  {m|2026-11-25T21:12:04Z}                 {m|│}
                                                                                 {m|│} {m|actor     }ada                                          {m|│}
 {m|Scheduled}  {m|2}                                                                    {m|│} {m|identity  }skilled-scratch/hello                        {m|│}
   {m|◌} digest                                                            {m|6d ago}    {m|│} {m|run       }20261125T211204Z-7c1e9a40                    {m|│}
   {m|◌} nightly-report                                                    {m|6d ago}    {m|│}                                                        {m|│}
                                                                                 {m|│} {m|Activity  1}                                            {m|│}
 {m|Done}  {m|1}                                                                         {m|│} {m|✓} Done                                          {m|6d ago} {m|│}
   {m|✓} hello                                                             {m|6d ago}    {m|╰────────────────────────────────────────────────────────╯}

 {m|Stopped}  {m|1}
   {m|⊘} archive                                                           {m|6d ago}

 {m|Failed}  {m|1}
   {f|✗} nightly-report                                                    {m|6d ago}

 {m|Recurring}  {m|2}
   {m|↻} digest                                                          {m|every 6h}
   {m|↻} nightly-report                                               {m|daily 02:00}








 {m|1 working · read 0s ago}                                                                                       {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M34 overlay-grant

Note: Grant confirmation at 140x40: the docked card in the main pane with the second option selected, the grant and confirm rows under the options and the inbox behind it muted.
Orca: Approval card: one card per ask, a title, the request and the replies as rows of one group (mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-44)

```frame id=M34 name=overlay-grant cols=140 rows=40 before=47-overlay-grant-confirm caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox (2)}   {m|3 Routines}   {m|4 Chat}
{m|─────────────────────}{b|━━━━━━━━━━}{m|┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots  4                       │ Inbox  2 need you · 1 expired}
                               {m|│}
  {m|A  archive                   │ Permission needed  1}
     {m|Last run ended 6d ago     │ ❯ ● Ship the release?                     6d ago}
                               {m|│      H  hello}
  {m|D  digest             6d ago │}
     {m|● Which channel?          │ Waiting for you  1}
                               {m|│   ● Which channel?                        6d ago}
{m|▌ H  hello              6d ago │      D  digest}
{m|▌    ● Ship the release?       │}
                               {m|│ Expired  1}
  {m|N  nightly-report            │     Delete the old runs?                  6d ago}
     {m|✗ Last run failed 6d ago  │     archive}
                               {m|│}
                               {m|│     Expired items stay listed and cannot be}
                               {m|│     answered.}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│ }{b|╭─ Permission needed} {b|────────────────────────────────────────────────────────────────────────────────────╮}
                               {m|│ }{b|│} {t| H } {m|hello · open · 6d ago}                                                                              {b|│}
                               {m|│ }{b|│}                                                                                                        {b|│}
                               {m|│ }{b|│} {b|Ship the release?}                                                                                      {b|│}
                               {m|│ }{b|│}                                                                                                        {b|│}
                               {m|│ }{b|│}   {m|1. }Approve once                                                                                      {b|│}
                               {m|│ }{b|│} {b|❯ }{m|2. }{b|Approve and stop asking for post from hello until 13:26 UTC}                                       {b|│}
                               {m|│ }{b|│}   {m|3. }Deny                                                                                              {b|│}
                               {m|│ }{b|│}   {m|4. }Type an answer…                                                                                   {b|│}
                               {m|│ }{b|│}                                                                                                        {b|│}
                               {m|│ }{b|│} {m|grant     }kind post · rung kind                                                                        {b|│}
                               {m|│ }{b|│}                                                                                                        {b|│}
                               {m|│ }{b|│} {m|confirm   }Approve this and stop asking for post from hello until 13:26 UTC?                            {b|│}
                               {m|│ }{b|│}                                                                                                        {b|│}
                               {m|│ }{b|│} {m|status   waiting for Enter · nothing is written yet}                                                    {b|│}
                               {m|│ }{b|╰────────────────────────────────────────────────────────────────────────────────────────────────────────╯}
 {m|Activity read 2m ago}
 Enter {m|confirm · }Esc {m|back}
 PgUp/PgDn {m|page · }Ctrl+C {m|close · }Ctrl+D {m|exit}
```

### M35 wide-120

Note: Activity at 120x40: no sidebar, the list at 60 columns and the card at 56 beside it, with the bot count at the right of the top bar.
Orca: Activity section: muted heading with its count, then icon, title, age at the right and a second line (src/renderer/src/components/bots/ActivitySection.tsx:30-50 and ActivityRowButton.tsx:18-60)

```frame id=M35 name=wide-120 cols=120 rows=40 before=none caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}                                                           {m|4 bots}
{m|────────}{b|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────────────────────}
 {b|Activity}  {m|2 need you · 1 working · 1 failed}                   {m|╭─ }{t| H } {b|hello} {m|──────────────────────────────────────────╮}
                                                               {m|│} {q|● }{b|1 needs you}                                        {m|│}
 {m|Needs you}  {m|2}                                                  {m|│}                                                      {m|│}
 {b|❯} {q|●} {b|hello}                                             {m|6d ago}  {m|│} {m|Needs you  1}                                         {m|│}
     {m|Ship the release?}                                         {m|│} {q|● }{b|Ship the release?}                                  {m|│}
   {q|●} digest                                            {m|6d ago}  {m|│}   {m|Wants your approval · Alt+2 → inbox}                {m|│}
     {m|Which channel?}                                            {m|│}                                                      {m|│}
                                                               {m|│} {m|This run}                                             {m|│}
 {m|Working}  {m|1}                                                    {m|│} {m|state     }needs you                                  {m|│}
   {w|◑} nightly-report                                       {m|now}  {m|│} {m|when      }6d ago  {m|2026-11-25T21:12:04Z}               {m|│}
                                                               {m|│} {m|actor     }ada                                        {m|│}
 {m|Scheduled}  {m|2}                                                  {m|│} {m|identity  }skilled-scratch/hello                      {m|│}
   {m|◌} digest                                            {m|6d ago}  {m|│} {m|run       }20261125T211204Z-7c1e9a40                  {m|│}
   {m|◌} nightly-report                                    {m|6d ago}  {m|│}                                                      {m|│}
                                                               {m|│} {m|Activity  1}                                          {m|│}
 {m|Done}  {m|1}                                                       {m|│} {m|✓} Done                                        {m|6d ago} {m|│}
   {m|✓} hello                                             {m|6d ago}  {m|╰──────────────────────────────────────────────────────╯}

 {m|Stopped}  {m|1}
   {m|⊘} archive                                           {m|6d ago}

 {m|Failed}  {m|1}
   {f|✗} nightly-report                                    {m|6d ago}

 {m|Recurring}  {m|2}
   {m|↻} digest                                          {m|every 6h}
   {m|↻} nightly-report                               {m|daily 02:00}








 {m|1 working · read 0s ago}                                                                   {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M36 colour-16

Note: Activity at 140x40 in the 16-colour look: the marks use yellow and red and the tile falls back to bold text.
Orca: Identity: monochrome and quiet, colour only for state (docs/STYLEGUIDE.md:5)

```frame id=M36 name=colour-16 cols=140 rows=40 before=05-activity-rows caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}
{m|────────}{b|━━━━━━━━━━}{m|─────────────┬────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots}  {m|4}                       {m|│} {b|Activity}  {m|2 need you · 1 working · 1 failed}       {m|╭─ }{b|[H] hello} {m|──────────────────────────────────────────╮}
                               {m|│}                                                   {m|│} {Y|● }{b|1 needs you}                                        {m|│}
 {b|[A]} archive                   {m|│} {m|Needs you}  {m|2}                                      {m|│}                                                      {m|│}
     {m|Last run ended 6d ago}     {m|│} {b|❯} {Y|●} {b|hello}                                 {m|6d ago}  {m|│} {m|Needs you  1}                                         {m|│}
                               {m|│}     {m|Ship the release?}                             {m|│} {Y|● }{b|Ship the release?}                                  {m|│}
 {b|[D]} digest             {m|6d ago} {m|│}   {Y|●} digest                                {m|6d ago}  {m|│}   {m|Wants your approval · Alt+2 → inbox}                {m|│}
     {Y|●} {m|Which channel?}          {m|│}     {m|Which channel?}                                {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|This run}                                             {m|│}
{b|▌[H]} {b|hello}              {m|6d ago} {m|│} {m|Working}  {m|1}                                        {m|│} {m|state     }needs you                                  {m|│}
{b|▌}    {Y|●} {m|Ship the release?}       {m|│}   {y|◑} nightly-report                           {m|now}  {m|│} {m|when      }6d ago  {m|2026-11-25T21:12:04Z}               {m|│}
                               {m|│}                                                   {m|│} {m|actor     }ada                                        {m|│}
 {b|[N]} nightly-report        {m|now} {m|│} {m|Scheduled}  {m|2}                                      {m|│} {m|identity  }skilled-scratch/hello                      {m|│}
     {y|◑} {m|Working}                 {m|│}   {m|◌} digest                                {m|6d ago}  {m|│} {m|run       }20261125T211204Z-7c1e9a40                  {m|│}
                               {m|│}   {m|◌} nightly-report                        {m|6d ago}  {m|│}                                                      {m|│}
                               {m|│}                                                   {m|│} {m|Activity  1}                                          {m|│}
                               {m|│} {m|Done}  {m|1}                                           {m|│} {m|✓} Done                                        {m|6d ago} {m|│}
                               {m|│}   {m|✓} hello                                 {m|6d ago}  {m|╰──────────────────────────────────────────────────────╯}
                               {m|│}
                               {m|│} {m|Stopped}  {m|1}
                               {m|│}   {m|⊘} archive                               {m|6d ago}
                               {m|│}
                               {m|│} {m|Failed}  {m|1}
                               {m|│}   {r|✗} nightly-report                        {m|6d ago}
                               {m|│}
                               {m|│} {m|Recurring}  {m|2}
                               {m|│}   {m|↻} digest                              {m|every 6h}
                               {m|│}   {m|↻} nightly-report                   {m|daily 02:00}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
                               {m|│}
 {m|1 working · read 0s ago}                                                                                       {Y|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M37 phone-activity

Note: Phone portrait at 46x36: the list, then the selected row as a short card docked above the status row.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70)

```frame id=M37 name=phone-activity cols=46 rows=36 before=none caret=none light=no
 {m|1 }{b|Activity}  {b|2}  {m|3}  {m|4}                   {m|4 bots}
{m|─}{b|━━━━━━━━━━}{m|───────────────────────────────────}
 {b|Activity}  {m|2 need you · 1 working}

 {m|Needs you}  {m|2}
 {b|❯} {q|●} {b|hello}                             {m|6d ago}
     {m|Ship the release?}
   {q|●} digest                            {m|6d ago}
     {m|Which channel?}
 {m|Working}  {m|1}
   {w|◑} nightly-report                       {m|now}
 {m|Scheduled}  {m|2}
   {m|◌} digest                            {m|6d ago}
   {m|◌} nightly-report                    {m|6d ago}
 {m|Done}  {m|1}
   {m|✓} hello                             {m|6d ago}
 {m|Stopped}  {m|1}
   {m|⊘} archive                           {m|6d ago}
 {m|Failed}  {m|1}
   {f|✗} nightly-report                    {m|6d ago}
 {m|Recurring}  {m|2}
   {m|↻} digest                          {m|every 6h}
   {m|↻} nightly-report               {m|daily 02:00}




 {m|╭─ }{t| H } {b|hello} {m|──────────────────────────────╮}
 {m|│} {q|● }{b|Ship the release?}                      {m|│}
 {m|│} {m|Wants your approval · Alt+2 → inbox}      {m|│}
 {m|│} {m|when  }6d ago                             {m|│}
 {m|│} {m|run   }20261125T211204Z-7c1e9a40          {m|│}
 {m|╰──────────────────────────────────────────╯}
                 {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select}
 {m|? help · Ctrl+C exit · Ctrl+D exit}
```

### M38 phone-inbox

Note: Phone portrait at 46x36: the Inbox with the selected ask repeated on the docked card.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70)

```frame id=M38 name=phone-inbox cols=46 rows=36 before=none caret=none light=no
 {m|1}  {m|2 }{b|Inbox (2)}  {m|3}  {m|4}                  {m|4 bots}
{m|────}{b|━━━━━━━━━━━}{m|───────────────────────────────}
 {b|Inbox}  {m|2 need you · 1 expired}

 {m|Permission needed}  {m|1}
 {b|❯} {q|●} {b|Ship the release?}                 {m|6d ago}
     {t| H } {m|hello}

 {m|Waiting for you}  {m|1}
   {q|●} Which channel?                    {m|6d ago}
     {t| D } {m|digest}

 {m|Expired}  {m|1}
     {m|Delete the old runs?}              {m|6d ago}
     {m|archive}

     {m|Expired items stay listed and cannot be}
     {m|answered.}









 {m|╭─ }{t| H } {b|hello} {m|──────────────────────────────╮}
 {m|│} {m|Wants your approval}                      {m|│}
 {m|│} {b|Ship the release?}                        {m|│}
 {m|│} {m|decision · expires 2026-11-26T21:12:04Z}  {m|│}
 {m|│} Enter {m|answers it.}                        {m|│}
 {m|╰──────────────────────────────────────────╯}
 {m|Activity read 2m ago}   
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select}
 {m|? help · Ctrl+C exit · Ctrl+D exit}
```

### M39 phone-routines

Note: Phone portrait at 46x36: the routines with the selected one on the docked card.
Orca: Upcoming: failed first, then running, then soonest, one line each with the next time at its end (src/renderer/src/components/bots/BotUpcomingSection.tsx:1-4 and bot-upcoming-copy.ts:42-67)

```frame id=M39 name=phone-routines cols=46 rows=36 before=none caret=none light=no
 {m|1}  {b|2}  {m|3 }{b|Routines}  {m|4}                   {m|4 bots}
{m|───────}{b|━━━━━━━━━━}{m|─────────────────────────────}
 {b|Routines}  {m|2 routines}

 {b|❯} {m|✓} {b|digest}                          {m|every 6h}
     tell {m|· until }"the digest is sent"
     {m|next 2026-12-01T00:15:00Z}
     {m|enabled · streak 0 · last completed}

   {f|✗} nightly-report               {m|daily 02:00}
     act {m|· until }"the report is filed"
     {m|next 2026-12-01T02:00:00Z}
     {m|enabled · streak 1 · last }{b|failed}














 {m|╭─ }{t| D } {b|digest} {m|─────────────────────────────╮}
 {m|│} {m|what      }the morning digest             {m|│}
 {m|│} {m|next      }2026-12-01T00:15:00Z           {m|│}
 {m|│} {m|last run  }20261130T181500Z-digest        {m|│}
 {m|│} {m|switch    }enabled · streak 0             {m|│}
 {m|╰──────────────────────────────────────────╯}
                 {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select}
 {m|? help · Ctrl+C exit · Ctrl+D exit}
```

### M40 phone-chat

Note: Phone portrait at 46x36: the conversation, the folded ask and the composer at rest.
Orca: Chat: your own message in a bordered bubble of at most 80 percent, the reply plain (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19). Folded ask: one line above the composer (mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx:19)

```frame id=M40 name=phone-chat cols=46 rows=36 before=none caret=none light=no
 {m|1}  {b|2}  {m|3}  {m|4 }{b|Chat}                       {m|4 bots}
{m|──────────}{b|━━━━━━}{m|──────────────────────────────}
 {b|Chat}  {m|hello · 4 messages}







               {m|╭─ }{b|ada }{m|→ hello  21:02 ───────╮}
               {m|│ }what changed on main since {m|│}
               {m|│ }yesterday?                 {m|│}
               {m|╰────────────────────────────╯}

 {m|✓ }{b|hello  }{m|21:03}
   Three merges: the lint fix, the changelog
   and the CI cache bump.

               {m|╭─ }{b|ada }{m|→ digest  21:04 ──────╮}
               {m|│ }@digest summarize the open {m|│}
               {m|│ }review threads             {m|│}
               {m|╰────────────────────────────╯}

 {m|✓ }{b|digest  }{m|21:04}
   Two threads wait on you: the release notes
   and the cache key.


 {q|● }{m|hello asks: }Ship the release? {m|· Alt+2}
 {m|╭─ hello} {m|──────────────────────────────────╮}
 {m|│} {m|❯ Enter to type}                          {m|│}
 {m|╰──────────────────────────────────────────╯}
                 {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ {m|scroll}
 {m|? help · b bot · Ctrl+C exit · Ctrl+D exit}
```

### M41 phone-approval

Note: Phone portrait at 46x36: the approval card docked at the bottom, every reply on its own row.
Orca: Approval card: one card per ask, a title, the request and the replies as rows of one group (mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-44)

```frame id=M41 name=phone-approval cols=46 rows=36 before=none caret=none light=no
 {m|1}  {m|2 }{b|Inbox (2)}  {m|3}  {m|4}                  {m|4 bots}
{m|────}{b|━━━━━━━━━━━}{m|───────────────────────────────}
 {m|Inbox  2 need you · 1 expired}

 {m|Permission needed  1}
 {m|❯ ● Ship the release?                 6d ago}
      {m|H  hello}

 {m|Waiting for you  1}
   {m|● Which channel?                    6d ago}
      {m|D  digest}

 {m|Expired  1}
     {m|Delete the old runs?              6d ago}
     {m|archive}

     {m|Expired items stay listed and cannot be}
     {m|answered.}




 {b|╭─ Permission needed} {b|──────────────────────╮}
 {b|│} {t| H } {m|hello · open · 6d ago}                {b|│}
 {b|│}                                          {b|│}
 {b|│} {b|Ship the release?}                        {b|│}
 {b|│}                                          {b|│}
 {b|│}   {m|1. }Approve once                        {b|│}
 {b|│}   {m|2. }Deny                                {b|│}
 {b|│}   {m|3. }Type an answer…                     {b|│}
 {b|│}                                          {b|│}
 {b|│} {m|status   ready}                           {b|│}
 {b|╰──────────────────────────────────────────╯}
 {m|Activity read 2m ago}
 ↑↓ {m|move · }1-9 {m|pick · }t {m|type · }Esc {m|close}
 Enter {m|pick · }Ctrl+C {m|close · }Ctrl+D {m|exit}
```

### M42 phone-empty

Note: Phone portrait at 46x36: the empty Activity tab.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70)

```frame id=M42 name=phone-empty cols=46 rows=36 before=none caret=none light=no
 {m|1 }{b|Activity}  {m|2}  {m|3}  {m|4}                   {m|4 bots}
{m|─}{b|━━━━━━━━━━}{m|───────────────────────────────────}
 {b|Activity}










                      {m|◌}
                 {b|No items yet}
  {m|When a bot takes on something for you, it}
   {m|shows up here with what it is doing and}
           {m|what it needs from you.}















 {m|0 working · read 0s ago}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select}
 {m|? help · Ctrl+C exit · Ctrl+D exit}
```

### M43 phone-wide-activity

Note: Phone landscape at 92x12: seven body rows and no card.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70)

```frame id=M43 name=phone-wide-activity cols=92 rows=12 before=none caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 Chat}                               {m|4 bots}
{m|────────}{b|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────}
 {b|Activity}  {m|2 need you · 1 working · 1 failed}

 {m|Needs you}  {m|2}
 {b|❯} {q|●} {b|hello}                                                                           {m|6d ago}
     {m|Ship the release?}
   {q|●} digest                                                                          {m|6d ago}
     {m|Which channel?}
 {m|1 working · read 0s ago}                                       {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M44 phone-wide-inbox

Note: Phone landscape at 92x12: the Inbox without a card.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70)

```frame id=M44 name=phone-wide-inbox cols=92 rows=12 before=none caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox (2)}   {m|3 Routines}   {m|4 Chat}                               {m|4 bots}
{m|─────────────────────}{b|━━━━━━━━━━━}{m|────────────────────────────────────────────────────────────}
 {b|Inbox}  {m|2 need you · 1 expired}

 {m|Permission needed}  {m|1}
 {b|❯} {q|●} {b|Ship the release?}                                                               {m|6d ago}
     {t| H } {m|hello}

 {m|Waiting for you}  {m|1}
 {m|Activity read 2m ago}   
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page · }Enter {m|open}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M45 phone-wide-routines

Note: Phone landscape at 92x12: the first routine in full and the second under it.
Orca: Upcoming: failed first, then running, then soonest, one line each with the next time at its end (src/renderer/src/components/bots/BotUpcomingSection.tsx:1-4 and bot-upcoming-copy.ts:42-67)

```frame id=M45 name=phone-wide-routines cols=92 rows=12 before=none caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox }{b|(2)}   {m|3 }{b|Routines}   {m|4 Chat}                               {m|4 bots}
{m|───────────────────────────────────}{b|━━━━━━━━━━}{m|───────────────────────────────────────────────}
 {b|Routines}  {m|2 routines}

 {b|❯} {m|✓} {b|digest}                                                                        {m|every 6h}
     tell {m|· until }"the digest is sent"
     {m|next 2026-12-01T00:15:00Z}
     {m|enabled · streak 0 · last completed}

 {m|Activity read 2m ago}                                          {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M46 phone-wide-chat

Note: Phone landscape at 92x12: the newest lines and a composer of one row.
Orca: Chat: your own message in a bordered bubble of at most 80 percent, the reply plain (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19)

```frame id=M46 name=phone-wide-chat cols=92 rows=12 before=none caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox }{b|(2)}   {m|3 Routines}   {m|4 }{b|Chat}                               {m|4 bots}
{m|────────────────────────────────────────────────}{b|━━━━━━}{m|──────────────────────────────────────}
 {b|Chat}  {m|hello · 4 messages}
 {m|▌ }{b|ada }{m|→ digest  21:04}
   @digest summarize the open review threads
 {m|✓ }{b|digest  }{m|21:04}
   Two threads wait on you: the release notes and the cache key.

 {m|❯ Enter to type}
 {m|Activity read 2m ago}                                          {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ {m|scroll · }PgUp/PgDn {m|page · }Enter {m|type}
 {m|/ commands · ? help · b bot · Ctrl+C exit · Ctrl+D exit}
```

### M47 phone-wide-approval

Note: Phone landscape at 92x12: the approval card takes the body, with its question and every reply.
Orca: Approval card: one card per ask, a title, the request and the replies as rows of one group (mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-44)

```frame id=M47 name=phone-wide-approval cols=92 rows=12 before=none caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox (2)}   {m|3 Routines}   {m|4 Chat}                               {m|4 bots}
{m|─────────────────────}{b|━━━━━━━━━━━}{m|────────────────────────────────────────────────────────────}
 {m|Inbox  2 need you · 1 expired}
 {b|╭─ Permission needed} {b|────────────────────────────────────────────────────────────────────╮}
 {b|│} {b|Ship the release?}                                                                      {b|│}
 {b|│}   {m|1. }Approve once                                                                      {b|│}
 {b|│}   {m|2. }Deny                                                                              {b|│}
 {b|│}   {m|3. }Type an answer…                                                                   {b|│}
 {b|╰────────────────────────────────────────────────────────────────────────────────────────╯}
 {m|Activity read 2m ago}
 ↑↓ {m|move · }1-9 {m|pick · }t {m|type · }n {m|deny · }y {m|approve once · }Esc {m|close}
 Enter {m|pick · }PgUp/PgDn {m|page · }Ctrl+C {m|close · }Ctrl+D {m|exit}
```

### M48 phone-wide-empty

Note: Phone landscape at 92x12: the empty Activity tab.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70)

```frame id=M48 name=phone-wide-empty cols=92 rows=12 before=none caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox}   {m|3 Routines}   {m|4 Chat}                                   {m|4 bots}
{m|────────}{b|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────}
 {b|Activity}

                                             {m|◌}
                                        {b|No items yet}
                  {m|When a bot takes on something for you, it shows up here}
                     {m|with what it is doing and what it needs from you.}

 {m|0 working · read 0s ago}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select · }PgUp/PgDn {m|page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M49 keyboard-activity

Note: Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The docked card keeps the selected row in view.
Orca: Phone terminal: the keyboard lifts the whole frame on the alternate screen, so the bottom rows stay (mobile/src/terminal/keyboard/terminal-keyboard-avoidance-lift.ts:9-35)

```frame id=M49 name=keyboard-activity cols=46 rows=16 before=none caret=none light=no
 {m|Recurring}  {m|2}
   {m|↻} digest                          {m|every 6h}
   {m|↻} nightly-report               {m|daily 02:00}




 {m|╭─ }{t| H } {b|hello} {m|──────────────────────────────╮}
 {m|│} {q|● }{b|Ship the release?}                      {m|│}
 {m|│} {m|Wants your approval · Alt+2 → inbox}      {m|│}
 {m|│} {m|when  }6d ago                             {m|│}
 {m|│} {m|run   }20261125T211204Z-7c1e9a40          {m|│}
 {m|╰──────────────────────────────────────────╯}
                 {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select}
 {m|? help · Ctrl+C exit · Ctrl+D exit}
```

### M50 keyboard-inbox

Note: Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The docked card keeps the selected ask in view.
Orca: Phone terminal: the keyboard lifts the whole frame on the alternate screen, so the bottom rows stay (mobile/src/terminal/keyboard/terminal-keyboard-avoidance-lift.ts:9-35)

```frame id=M50 name=keyboard-inbox cols=46 rows=16 before=none caret=none light=no







 {m|╭─ }{t| H } {b|hello} {m|──────────────────────────────╮}
 {m|│} {m|Wants your approval}                      {m|│}
 {m|│} {b|Ship the release?}                        {m|│}
 {m|│} {m|decision · expires 2026-11-26T21:12:04Z}  {m|│}
 {m|│} Enter {m|answers it.}                        {m|│}
 {m|╰──────────────────────────────────────────╯}
 {m|Activity read 2m ago}   
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select}
 {m|? help · Ctrl+C exit · Ctrl+D exit}
```

### M51 keyboard-routines

Note: Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The docked card keeps the selected routine in view.
Orca: Phone terminal: the keyboard lifts the whole frame on the alternate screen, so the bottom rows stay (mobile/src/terminal/keyboard/terminal-keyboard-avoidance-lift.ts:9-35)

```frame id=M51 name=keyboard-routines cols=46 rows=16 before=none caret=none light=no







 {m|╭─ }{t| D } {b|digest} {m|─────────────────────────────╮}
 {m|│} {m|what      }the morning digest             {m|│}
 {m|│} {m|next      }2026-12-01T00:15:00Z           {m|│}
 {m|│} {m|last run  }20261130T181500Z-digest        {m|│}
 {m|│} {m|switch    }enabled · streak 0             {m|│}
 {m|╰──────────────────────────────────────────╯}
                 {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 Alt+1..4 {m|tabs · }[ ] {m|cycle · }↑↓ jk {m|select}
 {m|? help · Ctrl+C exit · Ctrl+D exit}
```

### M52 keyboard-chat

Note: Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The composer, the folded ask and the newest reply stay in view.
Orca: Phone terminal: the keyboard lifts the whole frame on the alternate screen, so the bottom rows stay (mobile/src/terminal/keyboard/terminal-keyboard-avoidance-lift.ts:9-35)

```frame id=M52 name=keyboard-chat cols=46 rows=16 before=none caret=5,11 light=no
               {m|│ }@digest summarize the open {m|│}
               {m|│ }review threads             {m|│}
               {m|╰────────────────────────────╯}

 {m|✓ }{b|digest  }{m|21:04}
   Two threads wait on you: the release notes
   and the cache key.


 {q|● }{m|hello asks: }Ship the release? {m|· Alt+2}
 {b|╭─ hello} {b|──────────────────────────────────╮}
 {b|│} {b|❯ }                                       {b|│}
 {b|╰──────────────────────────────────────────╯}
                 {q|● }{b|2 need you }{m|· Alt+2 → inbox}
 {m|type message · }Enter {m|send · }Esc {m|leave}
 Ctrl+J {m|new line · }Ctrl+C {m|leave · }Ctrl+D {m|exit}
```

### M53 keyboard-approval

Note: Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The question and every reply stay in view.
Orca: Phone terminal: the keyboard lifts the whole frame on the alternate screen, so the bottom rows stay (mobile/src/terminal/keyboard/terminal-keyboard-avoidance-lift.ts:9-35)

```frame id=M53 name=keyboard-approval cols=46 rows=16 before=none caret=none light=no


 {b|╭─ Permission needed} {b|──────────────────────╮}
 {b|│} {t| H } {m|hello · open · 6d ago}                {b|│}
 {b|│}                                          {b|│}
 {b|│} {b|Ship the release?}                        {b|│}
 {b|│}                                          {b|│}
 {b|│}   {m|1. }Approve once                        {b|│}
 {b|│}   {m|2. }Deny                                {b|│}
 {b|│}   {m|3. }Type an answer…                     {b|│}
 {b|│}                                          {b|│}
 {b|│} {m|status   ready}                           {b|│}
 {b|╰──────────────────────────────────────────╯}
 {m|Activity read 2m ago}
 ↑↓ {m|move · }1-9 {m|pick · }t {m|type · }Esc {m|close}
 Enter {m|pick · }Ctrl+C {m|close · }Ctrl+D {m|exit}
```

