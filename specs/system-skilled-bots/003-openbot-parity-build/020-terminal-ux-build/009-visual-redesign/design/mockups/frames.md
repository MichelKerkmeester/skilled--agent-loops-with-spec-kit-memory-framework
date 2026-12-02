# Target frames

### M01 activity-rows

Note: Activity with rows at 140x40: the bots sidebar, the list with the ask under its row and the bot page of the selected row as plain text beside it, with no box.
Orca: Sidebar bot row: picture, name and age on one line, its newest line under it, healthy states unmarked (src/renderer/src/components/bots/BotSidebarRow.tsx:21-58). Activity section: muted heading with its count, then icon, title, age at the right and a second line (src/renderer/src/components/bots/ActivitySection.tsx:30-50 and ActivityRowButton.tsx:18-60). Bot panel: picture, name and its now line, then Needs you, Activity and Upcoming (src/renderer/src/components/bots/BotPanelHeader.tsx:54-85 and BotUpcomingSection.tsx:1-4)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M01 name=activity-rows cols=140 rows=40 before=05-activity-rows caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}
{m|───────}{b|━━━━━━━━━━━━}{m|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 need you · 1 working · 1 failed}                  {t| H } {b|hello}  {q|● }{m|1 needs you}
                              {m|│}
 {t| A } archive                  {m|│} {m|Needs you 2}                                        Ship the release?
     {m|Run ended 7d ago}         {m|│} {b|❯} {q|●} {b|hello}                                 {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
                              {m|│}     {m|Ship the release?}
 {t| D } digest            {m|7d ago} {m|│}   {q|●} digest                                {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {q|●}{m| Which channel?}         {m|│}     {m|Which channel?}                                 {m|by ada · skilled-scratch/hello}
                              {m|│}
{b|▌}{t| H } {b|hello}             {m|7d ago} {m|│} {m|Working 1}                                          {m|Activity 1}
{b|▌}    {q|●}{m| Ship the release?}      {m|│}   {w|◑} nightly-report                           {m|now}     {m|✓} Done{m| · 7d ago}
                              {m|│}
 {t| N } nightly-report       {m|now} {m|│} {m|Scheduled 2}
     {w|◑}{m| Working}                {m|│}   {m|◌} digest                                {m|6d ago}
                              {m|│}   {m|◌} nightly-report                        {m|6d ago}
                              {m|│}
                              {m|│} {m|Done 1}
                              {m|│}   {m|✓} hello                                 {m|7d ago}
                              {m|│}
                              {m|│} {m|Stopped 1}
                              {m|│}   {m|⊘} archive                               {m|7d ago}
                              {m|│}
                              {m|│} {m|Failed 1}
                              {m|│}   {f|✗} nightly-report                        {m|7d ago}
                              {m|│}
                              {m|│} {m|Recurring 2}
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
 {m|1 working · read 0s ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M02 inbox-rows

Note: Inbox with rows at 140x40: approvals first, then questions, then expired, with the whole question in the detail text and no tile in the rows.
Orca: Needs you group: approvals first, then questions, a glyph and the ask on one line (src/renderer/src/components/bots/BotNeedsYouSection.tsx:1-3 and BotNeedRow.tsx:63-180)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M02 name=inbox-rows cols=140 rows=40 before=10-inbox-rows caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox (2)}   {m|3 Routines}   {m|4 Chat}
{m|────────────────────}{b|━━━━━━━━━━┯━━}{m|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 need you · 1 expired}                             {t| H } {b|hello}  {m|Wants your approval}
                              {m|│}
 {t| A } archive                  {m|│} {m|Permission needed 1}                                {b|Ship the release?}
     {m|Run ended 7d ago}         {m|│} {b|❯} {q|●} {b|Ship the release?}                     {m|7d ago}
                              {m|│}     {m|hello}                                          {m|asked 7d ago · 25 Nov 21:12}
 {t| D } digest            {m|7d ago} {m|│}                                                    {m|expires in 20h · 3 Dec 18:00}
     {q|●}{m| Which channel?}         {m|│} {m|Waiting for you 1}
                              {m|│}   {q|●} Which channel?                        {m|7d ago}   {m|Enter answers it.}
{b|▌}{t| H } {b|hello}             {m|7d ago} {m|│}     {m|digest}
{b|▌}    {q|●}{m| Ship the release?}      {m|│}
                              {m|│} {m|Expired 1}
 {t| N } nightly-report           {m|│}     {m|Delete the old runs?}                  {m|7d ago}
     {f|✗}{m| Run failed 7d ago}      {m|│}     {m|archive}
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
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page · Enter open}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M03 inbox-detail

Note: Inbox detail at 140x40: the choice item is selected, so the detail shows its numbered options in text, then when it was asked and when it expires.
Orca: Needs you group: approvals first, then questions, a glyph and the ask on one line (src/renderer/src/components/bots/BotNeedsYouSection.tsx:1-3 and BotNeedRow.tsx:63-180)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M03 name=inbox-detail cols=140 rows=40 before=59-detail-wide caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox (2)}   {m|3 Routines}   {m|4 Chat}
{m|────────────────────}{b|━━━━━━━━━━┯━━}{m|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 need you · 1 expired}                             {t| D } {b|digest}  {m|Waiting for your answer}
                              {m|│}
 {t| A } archive                  {m|│} {m|Permission needed 1}                                {b|Which channel?}
     {m|Run ended 7d ago}         {m|│}   {q|●} Ship the release?                     {m|7d ago}
                              {m|│}     {m|hello}                                            {m|1. }email
{b|▌}{t| D } {b|digest}            {m|7d ago} {m|│}                                                      {m|2. }chat
{b|▌}    {q|●}{m| Which channel?}         {m|│} {m|Waiting for you 1}
                              {m|│} {b|❯} {q|●} {b|Which channel?}                        {m|7d ago}   {m|asked 7d ago · 25 Nov 21:05}
 {t| H } hello             {m|7d ago} {m|│}     {m|digest}                                         {m|expires in 20h · 3 Dec 18:00}
     {q|●}{m| Ship the release?}      {m|│}
                              {m|│} {m|Expired 1}                                          {m|Enter answers it.}
 {t| N } nightly-report           {m|│}     {m|Delete the old runs?}                  {m|7d ago}
     {f|✗}{m| Run failed 7d ago}      {m|│}     {m|archive}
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
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page · Enter open}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M04 routines-rows

Note: Routines with rows at 140x40: four lines a routine and the selected one as text, its schedule facts in one muted block that leaves out every value that is missing or zero.
Orca: Upcoming: failed first, then running, then soonest, one line each with the next time at its end (src/renderer/src/components/bots/BotUpcomingSection.tsx:1-4 and bot-upcoming-copy.ts:42-67)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M04 name=routines-rows cols=140 rows=40 before=15-routines-rows caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox} (2)   {m|3 }{b|Routines}   {m|4 Chat}
{m|──────────────────────────────┬───}{b|━━━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 routines}                                         {t| D } {b|digest}  {m|every 6h}
                              {m|│}
 {t| A } archive                  {m|│} {b|❯} {m|✓} {b|digest}                              {m|every 6h}   the morning digest
     {m|Run ended 7d ago}         {m|│}     {m|tell · until the digest is sent}                {m|tell · until the digest is sent}
                              {m|│}     {m|next in 2h · 3 Dec 00:15}
{b|▌}{t| D } {b|digest}            {m|7d ago} {m|│}     {m|enabled · last run completed}                   {m|next in 2h · 3 Dec 00:15}
{b|▌}    {q|●}{m| Which channel?}         {m|│}                                                    {m|last run completed 3h ago · 18:15}
                              {m|│}   {f|✗} nightly-report                   {m|daily 02:00}   {m|last fire 18:15 · on time}
 {t| H } hello             {m|7d ago} {m|│}     {m|act · until the report is filed}                {m|enabled}
     {q|●}{m| Ship the release?}      {m|│}     {m|next in 4h · 3 Dec 02:00}
                              {m|│}     {m|enabled · last run failed}
 {t| N } nightly-report           {m|│}
     {f|✗}{m| Run failed 7d ago}      {m|│}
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
 {m|Activity read 2m ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M05 chat-reply

Note: Chat with a reply at 140x40: one column. The operator turn is a band behind its text, the reply plain text after its mark, the facts of each turn one muted line under it, two columns in, and the composer between its two rules.
Orca: Chat: the transcript scrolls from the top of its pane with the composer pinned under it (src/renderer/src/components/native-chat/NativeChatTranscriptViewport.tsx:59), your own message in a bordered bubble of at most 80 percent, the reply plain (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19). Folded ask: one line above the composer (mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx:19)
Claude: Claude Code: the operator turn is a band behind its own text with the mark before it, the reply is plain text after a mark with a two column hang, one blank line between turns and a muted line of metadata after it (research/claude-code-shapes.md, CC-01 to CC-05)

```frame id=M05 name=chat-reply cols=140 rows=40 before=27-chat-rows caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 }{b|Chat}
{m|──────────────────────────────┬────────────────}{b|━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|hello · 4 messages · conversations/hello.jsonl}
                              {m|│}
 {t| A } archive                  {m|│} {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|what changed on main since yesterday? }
     {m|Run ended 7d ago}         {m|│} {m|  ada → hello · 25 Nov 21:02}
                              {m|│}
 {t| D } digest            {m|7d ago} {m|│} • Three merges: the lint fix, the changelog and the CI cache bump.
     {q|●}{m| Which channel?}         {m|│} {m|  hello · 25 Nov 21:03}
                              {m|│}
{b|▌}{t| H } {b|hello}             {m|7d ago} {m|│} {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|@digest summarize the open review threads }
{b|▌}    {q|●}{m| Ship the release?}      {m|│} {m|  ada → digest · 25 Nov 21:04}
                              {m|│}
 {t| N } nightly-report           {m|│} • Two threads wait on you: the release notes and the cache key.
     {f|✗}{m| Run failed 7d ago}      {m|│} {m|  digest · 25 Nov 21:04}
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
                              {m|│} {q|● }{m|hello asks: }Ship the release?{m| · Alt+2 → inbox}
                              {m|│} {m|────────────────────────────────────────────────────────────────────────────────────────────────── hello ──}
                              {m|│} {m|❯} {m|Enter to type}
                              {m|│} {m|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Activity read 2m ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page · Enter type}
 {m|/ commands · ? help · b bot · Ctrl+C exit · Ctrl+D exit}
```

### M06 overlay-approval

Note: Approval at 140x40: a rule across the main pane, the title and its facts on one line, the question and the numbered replies under it. No box, and the body behind it keeps its own weight while its selection mark is gone, because the panel holds the keys.
Orca: Approval card: one card per ask, a title, the request and the replies as rows of one group (mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-44)
Claude: Claude Code: a rule across the pane, a bold title, the request, numbered answers with the mark on the chosen one and a muted hint (research/claude-code-shapes.md, CC-11 and CC-12)

```frame id=M06 name=overlay-approval cols=140 rows=40 before=40-overlay-approval caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox (2)}   {m|3 Routines}   {m|4 Chat}
{m|────────────────────}{b|━━━━━━━━━━┯━━}{m|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 need you · 1 expired}
                              {m|│}
 {t| A } archive                  {m|│} {m|Permission needed 1}
     {m|Run ended 7d ago}         {m|│}   {q|●} {b|Ship the release?}                     {m|7d ago}
                              {m|│}     {m|hello}
 {t| D } digest            {m|7d ago} {m|│}
     {q|●}{m| Which channel?}         {m|│} {m|Waiting for you 1}
                              {m|│}   {q|●} Which channel?                        {m|7d ago}
{b|▌}{t| H } {b|hello}             {m|7d ago} {m|│}     {m|digest}
{b|▌}    {q|●}{m| Ship the release?}      {m|│}
                              {m|│} {m|Expired 1}
 {t| N } nightly-report           {m|│}     {m|Delete the old runs?}                  {m|7d ago}
     {f|✗}{m| Run failed 7d ago}      {m|│}     {m|archive}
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
                              {m|│} {b|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
                              {m|│} {b|Permission needed}{m|  hello · 7d ago}
                              {m|│}
                              {m|│} Ship the release?
                              {m|│}
                              {m|│}   {m|1. }Approve once
                              {m|│}   {m|2. }Deny
                              {m|│}   {m|3. }Type an answer…
                              {m|│}
 {m|Activity read 2m ago}
 {m|↑↓ move · 1-9 pick · t type · n deny · y approve once · Esc close}
 {m|Enter pick · PgUp/PgDn page · Ctrl+C close · Ctrl+D exit}
```

### M07 first-run

Note: First run at 140x40: plain lines from the top left, the next command under the line it belongs to and the four tabs with what fills each one. No card and no centring.
Orca: Landing page: the card and its list centred in the window, each action beside its key (src/renderer/src/components/onboarding/landing/Landing.tsx:254-285 and landing-layout.tsx:36-55). First bot card: Your AI teammate and one button (src/renderer/src/components/bots/SidebarBotsEmptyState.tsx:39-57)
Claude: Claude Code: the start screen is a few plain lines at the top left with the input at the bottom, no centred card (research/claude-code-shapes.md, CC-15)

```frame id=M07 name=first-run cols=140 rows=40 before=16-first-run caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox}   {m|3 Routines}   {m|4 Chat}
{m|───────}{b|━━━━━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {b|Your AI teammate}
 {m|No bot in this repository yet.}

 {m|✓ }bots CLI{m| answered the status read}
 {m|◌ }status index{m| not built yet}
   {m|⎿  }bots status --rebuild
 {m|◌ }bot{m| none installed}
   {m|⎿  }/bots:create{m| to write the first one}

 bots setup{m| sets up this repository and its first bot.}

 {m|The tabs fill in once a bot is installed.}
 {m|1 }Activity  {m|A run appears here once a bot has run.}
 {m|2 }Inbox     {m|A bot that needs an answer appears here.}
 {m|3 }Routines  {m|What a bot does, when it starts and when it is done.}
 {m|4 }Chat      {m|Write to a bot and read its reply.}



















 {m|Activity read 0s ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M08 activity-empty

Note: Empty Activity at 140x40: the bold title and two muted lines where the first row would stand, beside the sidebar that still names every bot.
Orca: Empty list: one glyph, a title and a muted sentence, centred (src/renderer/src/components/bots/items/BotItemsSection.tsx:93-102)
Claude: Claude Code: the start screen is a few plain lines at the top left with the input at the bottom, no centred card (research/claude-code-shapes.md, CC-15)

```frame id=M08 name=activity-empty cols=140 rows=40 before=04-activity-empty caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}
{m|───────}{b|━━━━━━━━━━━━}{m|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {b|No items yet}
                              {m|│} {m|When a bot takes on something for you, it shows up here}
 {t| A } archive                  {m|│} {m|with what it is doing and what it needs from you.}
     {m|Run ended 7d ago}         {m|│}
                              {m|│}
 {t| D } digest            {m|7d ago} {m|│}
     {q|●}{m| Which channel?}         {m|│}
                              {m|│}
 {t| H } hello             {m|7d ago} {m|│}
     {q|●}{m| Ship the release?}      {m|│}
                              {m|│}
 {t| N } nightly-report           {m|│}
     {f|✗}{m| Run failed 7d ago}      {m|│}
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
 {m|Activity read 0s ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M09 narrow-100

Note: Activity at 100x30: no sidebar, the list in 49 columns with as many blank rows between groups as fit, from the top, and the bot page of the selected row as text beside it.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M09 name=narrow-100 cols=100 rows=30 before=74-narrow caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}                                       {m|4 bots}
{m|───────}{b|━━━━━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────────────}
 {m|2 need you · 1 working · 1 failed}                   {t| H } {b|hello}  {q|● }{m|1 needs you}

 {m|Needs you 2}                                         Ship the release?
 {b|❯} {q|●} {b|hello}                                  {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
     {m|Ship the release?}
   {q|●} digest                                 {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {m|Which channel?}                                  {m|by ada · skilled-scratch/hello}

 {m|Working 1}                                           {m|Activity 1}
   {w|◑} nightly-report                            {m|now}     {m|✓} Done{m| · 7d ago}

 {m|Scheduled 2}
   {m|◌} digest                                 {m|6d ago}
   {m|◌} nightly-report                         {m|6d ago}

 {m|Done 1}
   {m|✓} hello                                  {m|7d ago}
 {m|Stopped 1}
   {m|⊘} archive                                {m|7d ago}
 {m|Failed 1}
   {f|✗} nightly-report                         {m|7d ago}
 {m|Recurring 2}
   {m|↻} digest                               {m|every 6h}
   {m|↻} nightly-report                    {m|daily 02:00}

 {m|1 working · read 0s ago}                                               {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M10 floor-24x8

Note: The 24x8 floor: the top bar collapses to digits, two Activity rows and the ask of the selected one show, because no caption row repeats the tab name.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M10 name=floor-24x8 cols=24 rows=8 before=77-tight-activity caret=none light=no
 {m|1 }{b|Activity}  {b|2}  {m|3}  {m|4}
{b|━━━━━━━━━━━━}{m|────────────}
 {b|❯} {q|●} {b|hello}       {m|7d ago}
     {m|Ship the release?}
   {q|●} digest      {m|7d ago}
   {q|● }2 need you{m| · Alt+2}
 {m|Alt+1..4 tabs}
 {m|? help · Ctrl+D exit}
```

### M11 inbox-empty

Note: Empty Inbox at 140x40: the tab carries no count and the all clear line stands where the first row would. Activity is not the open tab, so every sidebar line is a last result with its age.
Orca: All clear line: Nothing needs you (src/renderer/src/components/bots/items/BotItemsAllClear.tsx:15)
Claude: Claude Code: the start screen is a few plain lines at the top left with the input at the bottom, no centred card (research/claude-code-shapes.md, CC-15)

```frame id=M11 name=inbox-empty cols=140 rows=40 before=09-inbox-empty caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox}   {m|3 Routines}   {m|4 Chat}
{m|────────────────────}{b|━━━━━━━━━}{m|─┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {b|Nothing needs you}
                              {m|│} {m|A bot that needs an answer appears here.}
 {t| A } archive                  {m|│}
     {m|Run ended 7d ago}         {m|│}
                              {m|│}
 {t| D } digest                   {m|│}
     {m|Run ended 7d ago}         {m|│}
                              {m|│}
 {t| H } hello                    {m|│}
     {m|Run ended 7d ago}         {m|│}
                              {m|│}
 {t| N } nightly-report           {m|│}
     {f|✗}{m| Run failed 7d ago}      {m|│}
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
 {m|Activity read 2m ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page · Enter open}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M12 chat-typing

Note: Chat while typing at 140x40: the composer mark bold, the caret in the empty row and the placeholder one cell after it. The rules do not change, so nothing jumps.
Orca: Chat: your own message in a bordered bubble of at most 80 percent, the reply plain (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19)
Claude: Claude Code: a rule above and under the prompt mark, no box, a muted hint line under it and a muted label at the right above it (research/claude-code-shapes.md, CC-09 and CC-10)

```frame id=M12 name=chat-typing cols=140 rows=40 before=32-chat-typing caret=34,35 light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 }{b|Chat}
{m|──────────────────────────────┬────────────────}{b|━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|hello · 4 messages · conversations/hello.jsonl}
                              {m|│}
 {t| A } archive                  {m|│} {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|what changed on main since yesterday? }
     {m|Run ended 7d ago}         {m|│} {m|  ada → hello · 25 Nov 21:02}
                              {m|│}
 {t| D } digest            {m|7d ago} {m|│} • Three merges: the lint fix, the changelog and the CI cache bump.
     {q|●}{m| Which channel?}         {m|│} {m|  hello · 25 Nov 21:03}
                              {m|│}
{b|▌}{t| H } {b|hello}             {m|7d ago} {m|│} {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|@digest summarize the open review threads }
{b|▌}    {q|●}{m| Ship the release?}      {m|│} {m|  ada → digest · 25 Nov 21:04}
                              {m|│}
 {t| N } nightly-report           {m|│} • Two threads wait on you: the release notes and the cache key.
     {f|✗}{m| Run failed 7d ago}      {m|│} {m|  digest · 25 Nov 21:04}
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
                              {m|│} {q|● }{m|hello asks: }Ship the release?{m| · Alt+2 → inbox}
                              {m|│} {m|────────────────────────────────────────────────────────────────────────────────────────────────── hello ──}
                              {m|│} {b|❯}   {m|Enter sends}
                              {m|│} {m|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Activity read 2m ago}
 {m|type message · Enter send · ↑↓ history · Bksp delete · Esc leave · Ctrl+U clear}
 {m|Ctrl+J new line · ←→ Home End move · Ctrl+C leave · Ctrl+D exit}
```

### M13 command-menu

Note: Command menu at 140x40: a rule, the filter line and its one entry in two columns, with no frame.
Orca: Jump palette: a selected row with an inset ring and key hints at the foot (src/renderer/src/assets/main.css:2267-2285)
Claude: Claude Code: entries in two columns beside the input with the chosen one marked, no frame (research/claude-code-shapes.md, CC-13)

```frame id=M13 name=command-menu cols=140 rows=40 before=53-palette-filter caret=36,33 light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}
{m|───────}{b|━━━━━━━━━━━━}{m|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 need you · 1 working · 1 failed}                  {t| H } {b|hello}  {q|● }{m|1 needs you}
                              {m|│}
 {t| A } archive                  {m|│} {m|Needs you 2}                                        Ship the release?
     {m|Run ended 7d ago}         {m|│}   {q|●} {b|hello}                                 {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
                              {m|│}     {m|Ship the release?}
 {t| D } digest            {m|7d ago} {m|│}   {q|●} digest                                {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {q|●}{m| Which channel?}         {m|│}     {m|Which channel?}                                 {m|by ada · skilled-scratch/hello}
                              {m|│}
{b|▌}{t| H } {b|hello}             {m|7d ago} {m|│} {m|Working 1}                                          {m|Activity 1}
{b|▌}    {q|●}{m| Ship the release?}      {m|│}   {w|◑} nightly-report                           {m|now}     {m|✓} Done{m| · 7d ago}
                              {m|│}
 {t| N } nightly-report       {m|now} {m|│} {m|Scheduled 2}
     {w|◑}{m| Working}                {m|│}   {m|◌} digest                                {m|6d ago}
                              {m|│}   {m|◌} nightly-report                        {m|6d ago}
                              {m|│}
                              {m|│} {m|Done 1}
                              {m|│}   {m|✓} hello                                 {m|7d ago}
                              {m|│}
                              {m|│} {m|Stopped 1}
                              {m|│}   {m|⊘} archive                               {m|7d ago}
                              {m|│}
                              {m|│} {m|Failed 1}
                              {m|│}   {f|✗} nightly-report                        {m|7d ago}
                              {m|│}
                              {m|│} {m|Recurring 2}
                              {m|│}   {m|↻} digest                              {m|every 6h}
                              {m|│}   {m|↻} nightly-report                   {m|daily 02:00}
                              {m|│}
                              {m|│} {b|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
                              {m|│} {b|Commands}                                                                                             {m|1 of 1}
                              {m|│}
                              {m|│} /run
                              {m|│}
                              {m|│} {b|❯ run}{m|      bots run -- hello}
                              {m|│}
 {m|1 working · read 0s ago}
 {m|type to filter · ↑↓ select · Bksp delete · Enter select · Esc close}
 {m|Ctrl+C close · Ctrl+D exit}
```

### M14 no-color

Note: Activity at 140x40 in the monochrome look: every mark and the tile draw in bold text, with no colour.
Orca: Status shapes: orange dot, half ring, dashed ring, check, slashed circle (src/renderer/src/components/bots/items/BotItemStatusIcon.tsx:1-4)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M14 name=no-color cols=140 rows=40 before=81-no-color caret=none light=no
 {b|bots}   {d|1 }{b|Activity}   {d|2 Inbox} (2)   {d|3 Routines}   {d|4 Chat}
{d|───────}{b|━━━━━━━━━━━━}{d|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {d|Bots 4}                       {d|│} {d|2 need you · 1 working · 1 failed}                  {b|[H]} {b|hello}  {b|● }{d|1 needs you}
                              {d|│}
 {b|[A]} archive                  {d|│} {d|Needs you 2}                                        Ship the release?
     {d|Run ended 7d ago}         {d|│} {b|❯} {b|●} {b|hello}                                 {d|7d ago}   {d|Wants your approval · Alt+2 → inbox}
                              {d|│}     {d|Ship the release?}
 {b|[D]} digest            {d|7d ago} {d|│}   {b|●} digest                                {d|7d ago}   {d|asked 7d ago · 25 Nov 21:12}
     {b|●}{d| Which channel?}         {d|│}     {d|Which channel?}                                 {d|by ada · skilled-scratch/hello}
                              {d|│}
{b|▌[H]} {b|hello}             {d|7d ago} {d|│} {d|Working 1}                                          {d|Activity 1}
{b|▌}    {b|●}{d| Ship the release?}      {d|│}   ◑ nightly-report                           {d|now}     {d|✓} Done{d| · 7d ago}
                              {d|│}
 {b|[N]} nightly-report       {d|now} {d|│} {d|Scheduled 2}
     ◑{d| Working}                {d|│}   {d|◌} digest                                {d|6d ago}
                              {d|│}   {d|◌} nightly-report                        {d|6d ago}
                              {d|│}
                              {d|│} {d|Done 1}
                              {d|│}   {d|✓} hello                                 {d|7d ago}
                              {d|│}
                              {d|│} {d|Stopped 1}
                              {d|│}   {d|⊘} archive                               {d|7d ago}
                              {d|│}
                              {d|│} {d|Failed 1}
                              {d|│}   ✗ nightly-report                        {d|7d ago}
                              {d|│}
                              {d|│} {d|Recurring 2}
                              {d|│}   {d|↻} digest                              {d|every 6h}
                              {d|│}   {d|↻} nightly-report                   {d|daily 02:00}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
 {d|1 working · read 0s ago}
 {d|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {d|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M15 ascii

Note: Activity at 140x40 in the monochrome ASCII look: every glyph has an ASCII stand-in, so the marks read ! * o + - x r and the rules read - and |.
Orca: Status shapes: orange dot, half ring, dashed ring, check, slashed circle (src/renderer/src/components/bots/items/BotItemStatusIcon.tsx:1-4)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M15 name=ascii cols=140 rows=40 before=83-ascii-activity caret=none light=no
 {b|bots}   {d|1 }{b|Activity}   {d|2 Inbox} (2)   {d|3 Routines}   {d|4 Chat}
{d|-------}{b|============}{d|-----------+-------------------------------------------------------------------------------------------------------------}
 {d|Bots 4}                       {d||} {d|2 need you - 1 working - 1 failed}                  {b|[H]} {b|hello}  {b|! }{d|1 needs you}
                              {d||}
 {b|[A]} archive                  {d||} {d|Needs you 2}                                        Ship the release?
     {d|Run ended 7d ago}         {d||} {b|>} {b|!} {b|hello}                                 {d|7d ago}   {d|Wants your approval - Alt+2 > inbox}
                              {d||}     {d|Ship the release?}
 {b|[D]} digest            {d|7d ago} {d||}   {b|!} digest                                {d|7d ago}   {d|asked 7d ago - 25 Nov 21:12}
     {b|!}{d| Which channel?}         {d||}     {d|Which channel?}                                 {d|by ada - skilled-scratch/hello}
                              {d||}
{b||[H]} {b|hello}             {d|7d ago} {d||} {d|Working 1}                                          {d|Activity 1}
{b||}    {b|!}{d| Ship the release?}      {d||}   * nightly-report                           {d|now}     {d|+} Done{d| - 7d ago}
                              {d||}
 {b|[N]} nightly-report       {d|now} {d||} {d|Scheduled 2}
     *{d| Working}                {d||}   {d|o} digest                                {d|6d ago}
                              {d||}   {d|o} nightly-report                        {d|6d ago}
                              {d||}
                              {d||} {d|Done 1}
                              {d||}   {d|+} hello                                 {d|7d ago}
                              {d||}
                              {d||} {d|Stopped 1}
                              {d||}   {d|-} archive                               {d|7d ago}
                              {d||}
                              {d||} {d|Failed 1}
                              {d||}   x nightly-report                        {d|7d ago}
                              {d||}
                              {d||} {d|Recurring 2}
                              {d||}   {d|r} digest                              {d|every 6h}
                              {d||}   {d|r} nightly-report                   {d|daily 02:00}
                              {d||}
                              {d||}
                              {d||}
                              {d||}
                              {d||}
                              {d||}
                              {d||}
                              {d||}
 {d|1 working - read 0s ago}
 {d|Alt+1..4 tabs - [ ] cycle - ^v jk select - PgUp/PgDn page}
 {d|/ commands - ? help - Ctrl+C exit - Ctrl+D exit}
```

### M16 floor-24x8-chat

Note: Chat at the 24x8 floor: the newest line clipped, its metadata and the bare composer row.
Orca: No matching Orca screen
Claude: Claude Code: the operator turn is a band behind its own text with the mark before it, the reply is plain text after a mark with a two column hang, one blank line between turns and a muted line of metadata after it (research/claude-code-shapes.md, CC-01 to CC-05)

```frame id=M16 name=floor-24x8-chat cols=24 rows=8 before=80-tight-chat caret=none light=no
 {m|1}  {b|2}  {m|3}  {m|4 }{b|Chat}
{m|─────────}{b|━━━━━━━━}{m|───────}
 • Two threads wait on…
   {m|digest · 21:04}
 {m|❯ Enter to type}
   {q|● }2 need you{m| · Alt+2}
 {m|Alt+1..4 tabs}
 {m|? help · Ctrl+D exit}
```

### M17 help-panel

Note: Help panel at 140x40: a rule, then the context name and the command menu name in bold with their keys in three plain columns of one weight. The rule and the footer say it is a panel, so it carries no title.
Orca: Jump palette: a selected row with an inset ring and key hints at the foot (src/renderer/src/assets/main.css:2267-2285)
Claude: Claude Code: plain columns under the input in one weight, no frame (research/claude-code-shapes.md, CC-14)

```frame id=M17 name=help-panel cols=140 rows=40 before=56-help-panel caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}
{m|───────}{b|━━━━━━━━━━━━}{m|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 need you · 1 working · 1 failed}                  {t| H } {b|hello}  {q|● }{m|1 needs you}
                              {m|│}
 {t| A } archive                  {m|│} {m|Needs you 2}                                        Ship the release?
     {m|Run ended 7d ago}         {m|│}   {q|●} {b|hello}                                 {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
                              {m|│}     {m|Ship the release?}
 {t| D } digest            {m|7d ago} {m|│}   {q|●} digest                                {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {q|●}{m| Which channel?}         {m|│}     {m|Which channel?}                                 {m|by ada · skilled-scratch/hello}
                              {m|│} {m|Working 1}
{b|▌}{t| H } {b|hello}             {m|7d ago} {m|│}   {w|◑} nightly-report                           {m|now}   {m|Activity 1}
{b|▌}    {q|●}{m| Ship the release?}      {m|│} {m|Scheduled 2}                                          {m|✓} Done{m| · 7d ago}
                              {m|│}   {m|◌} digest                                {m|6d ago}
 {t| N } nightly-report       {m|now} {m|│}   {m|◌} nightly-report                        {m|6d ago}
     {w|◑}{m| Working}                {m|│} {m|Done 1}
                              {m|│}   {m|✓} hello                                 {m|7d ago}
                              {m|│} {m|Stopped 1}
                              {m|│}   {m|⊘} archive                               {m|7d ago}
                              {m|│} {m|Failed 1}
                              {m|│}   {f|✗} nightly-report                        {m|7d ago}
                              {m|│} {m|Recurring 2}
                              {m|│}   {m|↻} digest                              {m|every 6h}
                              {m|│}   {m|↻} nightly-report                   {m|daily 02:00}
                              {m|│}
                              {m|│} {b|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
                              {m|│} {b|Activity tab}
                              {m|│} Alt+1..4 tabs           [ ] cycle               ↑↓ jk select
                              {m|│} PgUp/PgDn page          / commands              ? help
                              {m|│} Ctrl+C exit             Ctrl+D exit             Ctrl+P commands
                              {m|│} r refresh               Ctrl+L redraw           Ctrl+Z suspend
                              {m|│} Enter open
                              {m|│}
                              {m|│} {b|Command menu}
                              {m|│} ↑↓ select               type to filter          Bksp delete
                              {m|│} Enter select            Esc close               Enter confirm
                              {m|│} Esc back                Ctrl+C close            y run
                              {m|│}
 {m|1 working · read 0s ago}
 {m|↑↓ PgUp/PgDn scroll · Esc/? close}
 {m|Ctrl+C close · Ctrl+D exit}
```

### M18 light-terminal

Note: Activity at 140x40 on a light terminal: the same frame drawn for a light background.
Orca: Identity: monochrome and quiet, colour only for state (docs/STYLEGUIDE.md:5)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M18 name=light-terminal cols=140 rows=40 before=05-activity-rows caret=none light=yes
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}
{m|───────}{b|━━━━━━━━━━━━}{m|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 need you · 1 working · 1 failed}                  {t| H } {b|hello}  {q|● }{m|1 needs you}
                              {m|│}
 {t| A } archive                  {m|│} {m|Needs you 2}                                        Ship the release?
     {m|Run ended 7d ago}         {m|│} {b|❯} {q|●} {b|hello}                                 {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
                              {m|│}     {m|Ship the release?}
 {t| D } digest            {m|7d ago} {m|│}   {q|●} digest                                {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {q|●}{m| Which channel?}         {m|│}     {m|Which channel?}                                 {m|by ada · skilled-scratch/hello}
                              {m|│}
{b|▌}{t| H } {b|hello}             {m|7d ago} {m|│} {m|Working 1}                                          {m|Activity 1}
{b|▌}    {q|●}{m| Ship the release?}      {m|│}   {w|◑} nightly-report                           {m|now}     {m|✓} Done{m| · 7d ago}
                              {m|│}
 {t| N } nightly-report       {m|now} {m|│} {m|Scheduled 2}
     {w|◑}{m| Working}                {m|│}   {m|◌} digest                                {m|6d ago}
                              {m|│}   {m|◌} nightly-report                        {m|6d ago}
                              {m|│}
                              {m|│} {m|Done 1}
                              {m|│}   {m|✓} hello                                 {m|7d ago}
                              {m|│}
                              {m|│} {m|Stopped 1}
                              {m|│}   {m|⊘} archive                               {m|7d ago}
                              {m|│}
                              {m|│} {m|Failed 1}
                              {m|│}   {f|✗} nightly-report                        {m|7d ago}
                              {m|│}
                              {m|│} {m|Recurring 2}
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
 {m|1 working · read 0s ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M19 chat-typing-80x24

Note: Chat while typing at 80x24: the same column at 78 columns, the newest reply above the composer.
Orca: Chat: your own message in a bordered bubble of at most 80 percent, the reply plain (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19)
Claude: Claude Code: a rule above and under the prompt mark, no box, a muted hint line under it and a muted label at the right above it (research/claude-code-shapes.md, CC-09 and CC-10)

```frame id=M19 name=chat-typing-80x24 cols=80 rows=24 before=none caret=3,19 light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 }{b|Chat}                   {m|4 bots}
{m|───────────────────────────────────────────────}{b|━━━━━━━━}{m|─────────────────────────}
 {m|hello · 4 messages}



 {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|what changed on main since yesterday? }
 {m|  ada → hello · 25 Nov 21:02}

 • Three merges: the lint fix, the changelog and the CI cache bump.
 {m|  hello · 25 Nov 21:03}

 {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|@digest summarize the open review threads }
 {m|  ada → digest · 25 Nov 21:04}

 • Two threads wait on you: the release notes and the cache key.
 {m|  digest · 25 Nov 21:04}

 {m|───────────────────────────────────────────────────────────────────── hello ──}
 {b|❯}   {m|Enter sends}
 {m|──────────────────────────────────────────────────────────────────────────────}
 {m|Activity read 2m ago}                              {q|● }2 need you{m| · Alt+2 → inbox}
 {m|type message · Enter send · ↑↓ history · Bksp delete · Esc leave · Ctrl+U clear}
 {m|Ctrl+J new line · ←→ Home End move · Ctrl+C leave · Ctrl+D exit}
```

### M20 failure-line

Note: Failure line at 140x40: the mark in the failed hue, its words in text and the failed flag at the right of the top bar.
Orca: Load failure: a title and the error (mobile/src/bots/MobileBotActivityTab.tsx:105-112)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M20 name=failure-line cols=140 rows=40 before=62-status-failure-line caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}                                                                        {b|status failed}
{m|───────}{b|━━━━━━━━━━━━}{m|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 need you · 1 working · 1 failed}                  {t| H } {b|hello}  {q|● }{m|1 needs you}
                              {m|│}
 {t| A } archive                  {m|│} {m|Needs you 2}                                        Ship the release?
     {m|Run ended 7d ago}         {m|│} {b|❯} {q|●} {b|hello}                                 {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
                              {m|│}     {m|Ship the release?}
 {t| D } digest            {m|7d ago} {m|│}   {q|●} digest                                {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {q|●}{m| Which channel?}         {m|│}     {m|Which channel?}                                 {m|by ada · skilled-scratch/hello}
                              {m|│}
{b|▌}{t| H } {b|hello}             {m|7d ago} {m|│} {m|Working 1}                                          {m|Activity 1}
{b|▌}    {q|●}{m| Ship the release?}      {m|│}   {w|◑} nightly-report                           {m|now}     {m|✓} Done{m| · 7d ago}
                              {m|│}
 {t| N } nightly-report       {m|now} {m|│} {m|Scheduled 2}
     {w|◑}{m| Working}                {m|│}   {m|◌} digest                                {m|6d ago}
                              {m|│}   {m|◌} nightly-report                        {m|6d ago}
                              {m|│}
                              {m|│} {m|Done 1}
                              {m|│}   {m|✓} hello                                 {m|7d ago}
                              {m|│}
                              {m|│} {m|Stopped 1}
                              {m|│}   {m|⊘} archive                               {m|7d ago}
                              {m|│}
                              {m|│} {m|Failed 1}
                              {m|│}   {f|✗} nightly-report                        {m|7d ago}
                              {m|│}
                              {m|│} {m|Recurring 2}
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
 {f|✗ }bots: status --json exited 1: index locked
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M21 warning-flag

Note: Warning flag at 140x40: the listener flag takes the right of the top bar.
Orca: Tabs: a foreground line marks the active tab (docs/reference/plugin-theme-tokens.md:56)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M21 name=warning-flag cols=140 rows=40 before=20-header-listener-down caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}                                                              {b|listener down: telegram}
{m|───────}{b|━━━━━━━━━━━━}{m|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 need you · 1 working · 1 failed}                  {t| H } {b|hello}  {q|● }{m|1 needs you}
                              {m|│}
 {t| A } archive                  {m|│} {m|Needs you 2}                                        Ship the release?
     {m|Run ended 7d ago}         {m|│} {b|❯} {q|●} {b|hello}                                 {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
                              {m|│}     {m|Ship the release?}
 {t| D } digest            {m|7d ago} {m|│}   {q|●} digest                                {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {q|●}{m| Which channel?}         {m|│}     {m|Which channel?}                                 {m|by ada · skilled-scratch/hello}
                              {m|│}
{b|▌}{t| H } {b|hello}             {m|7d ago} {m|│} {m|Working 1}                                          {m|Activity 1}
{b|▌}    {q|●}{m| Ship the release?}      {m|│}   {w|◑} nightly-report                           {m|now}     {m|✓} Done{m| · 7d ago}
                              {m|│}
 {t| N } nightly-report       {m|now} {m|│} {m|Scheduled 2}
     {w|◑}{m| Working}                {m|│}   {m|◌} digest                                {m|6d ago}
                              {m|│}   {m|◌} nightly-report                        {m|6d ago}
                              {m|│}
                              {m|│} {m|Done 1}
                              {m|│}   {m|✓} hello                                 {m|7d ago}
                              {m|│}
                              {m|│} {m|Stopped 1}
                              {m|│}   {m|⊘} archive                               {m|7d ago}
                              {m|│}
                              {m|│} {m|Failed 1}
                              {m|│}   {f|✗} nightly-report                        {m|7d ago}
                              {m|│}
                              {m|│} {m|Recurring 2}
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
 {m|1 working · read 0s ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M22 stale

Note: Stale at 140x40: the stale word in bold in place of the counts, the rows kept and the failure line under them.
Orca: Activity section: muted heading with its count, then icon, title, age at the right and a second line (src/renderer/src/components/bots/ActivitySection.tsx:30-50 and ActivityRowButton.tsx:18-60)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M22 name=stale cols=140 rows=40 before=03-activity-stale caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}
{m|───────}{b|━━━━━━━━━━━━}{m|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {b|stale 0s}                                           {t| H } {b|hello}  {q|● }{m|1 needs you}
                              {m|│}
 {t| A } archive                  {m|│} {m|Needs you 2}                                        Ship the release?
     {m|Run ended 7d ago}         {m|│} {b|❯} {q|●} {b|hello}                                 {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
                              {m|│}     {m|Ship the release?}
 {t| D } digest            {m|7d ago} {m|│}   {q|●} digest                                {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {q|●}{m| Which channel?}         {m|│}     {m|Which channel?}                                 {m|by ada · skilled-scratch/hello}
                              {m|│}
{b|▌}{t| H } {b|hello}             {m|7d ago} {m|│} {m|Working 1}                                          {m|Activity 1}
{b|▌}    {q|●}{m| Ship the release?}      {m|│}   {w|◑} nightly-report                           {m|now}     {m|✓} Done{m| · 7d ago}
                              {m|│}
 {t| N } nightly-report       {m|now} {m|│} {m|Scheduled 2}
     {w|◑}{m| Working}                {m|│}   {m|◌} digest                                {m|6d ago}
                              {m|│}   {m|◌} nightly-report                        {m|6d ago}
                              {m|│}
                              {m|│} {m|Done 1}
                              {m|│}   {m|✓} hello                                 {m|7d ago}
                              {m|│}
                              {m|│} {m|Stopped 1}
                              {m|│}   {m|⊘} archive                               {m|7d ago}
                              {m|│}
                              {m|│} {m|Failed 1}
                              {m|│}   {f|✗} nightly-report                        {m|7d ago}
                              {m|│}
                              {m|│} {m|Recurring 2}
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
 {f|✗ }bots: activity --json exited 1: index locked
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M23 loading

Note: Loading at 140x40: the loading line where the first row will stand and the command muted. No Activity read has landed yet, so the status row gives no working count and the sidebar no working line.
Orca: Loading line (mobile/src/bots/MobileBotActivityTab.tsx:114)
Claude: Claude Code: one line with a glyph, a word and the elapsed time in the muted colour, where the reply will appear (research/claude-code-shapes.md, CC-06)

```frame id=M23 name=loading cols=140 rows=40 before=01-activity-loading caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}
{m|───────}{b|━━━━━━━━━━━━}{m|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} Loading activity…{m|  bots activity --json}
                              {m|│}
 {t| A } archive                  {m|│}
     {m|Run ended 7d ago}         {m|│}
                              {m|│}
 {t| D } digest            {m|7d ago} {m|│}
     {q|●}{m| Which channel?}         {m|│}
                              {m|│}
 {t| H } hello             {m|7d ago} {m|│}
     {q|●}{m| Ship the release?}      {m|│}
                              {m|│}
 {t| N } nightly-report           {m|│}
     {f|✗}{m| Run failed 7d ago}      {m|│}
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

 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M24 overlay-selected

Note: Question overlay at 140x40: the first option is selected, so the only mark on the screen stands before it.
Orca: Approval card: one card per ask, a title, the request and the replies as rows of one group (mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-44)
Claude: Claude Code: a rule across the pane, a bold title, the request, numbered answers with the mark on the chosen one and a muted hint (research/claude-code-shapes.md, CC-11 and CC-12)

```frame id=M24 name=overlay-selected cols=140 rows=40 before=41-overlay-question caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox (2)}   {m|3 Routines}   {m|4 Chat}
{m|────────────────────}{b|━━━━━━━━━━┯━━}{m|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 need you · 1 expired}
                              {m|│}
 {t| A } archive                  {m|│} {m|Permission needed 1}
     {m|Run ended 7d ago}         {m|│}   {q|●} Ship the release?                     {m|7d ago}
                              {m|│}     {m|hello}
{b|▌}{t| D } {b|digest}            {m|7d ago} {m|│}
{b|▌}    {q|●}{m| Which channel?}         {m|│} {m|Waiting for you 1}
                              {m|│}   {q|●} {b|Which channel?}                        {m|7d ago}
 {t| H } hello             {m|7d ago} {m|│}     {m|digest}
     {q|●}{m| Ship the release?}      {m|│}
                              {m|│} {m|Expired 1}
 {t| N } nightly-report           {m|│}     {m|Delete the old runs?}                  {m|7d ago}
     {f|✗}{m| Run failed 7d ago}      {m|│}     {m|archive}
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
                              {m|│} {b|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
                              {m|│} {b|Question}{m|  digest · 7d ago}
                              {m|│}
                              {m|│} Which channel?
                              {m|│}
                              {m|│} {b|❯ }{m|1. }{b|email}
                              {m|│}   {m|2. }chat
                              {m|│}   {m|3. }Deny
                              {m|│}   {m|4. }Type an answer…
                              {m|│}
 {m|Activity read 2m ago}
 {m|↑↓ move · 1-9 pick · t type · n deny · Esc close}
 {m|Enter pick · PgUp/PgDn page · Ctrl+C close · Ctrl+D exit}
```

### M25 bot-page

Note: The bot page of digest at 140x40: the Scheduled row selected in the list and digest marked in the sidebar. The detail gives its ask, its run facts in one muted block and its upcoming routine under a heading.
Orca: Bot panel: picture, name and its now line, then Needs you, Activity and Upcoming (src/renderer/src/components/bots/BotPanelHeader.tsx:54-85 and BotUpcomingSection.tsx:1-4)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M25 name=bot-page cols=140 rows=40 before=05-activity-rows caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}
{m|───────}{b|━━━━━━━━━━━━}{m|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 need you · 1 working · 1 failed}                  {t| D } {b|digest}  {q|● }{m|1 needs you}
                              {m|│}
 {t| A } archive                  {m|│} {m|Needs you 2}                                        Which channel?
     {m|Run ended 7d ago}         {m|│}   {q|●} hello                                 {m|7d ago}   {m|Waiting for your answer · Alt+2 → inbox}
                              {m|│}     {m|Ship the release?}
{b|▌}{t| D } {b|digest}            {m|7d ago} {m|│}   {q|●} digest                                {m|7d ago}   {m|scheduled · 6d ago · 26 Nov 00:15 · every 6h}
{b|▌}    {q|●}{m| Which channel?}         {m|│}     {m|Which channel?}                                 {m|by ada · skilled-scratch/hello}
                              {m|│}
 {t| H } hello             {m|7d ago} {m|│} {m|Working 1}                                          {m|Upcoming 1}
     {q|●}{m| Ship the release?}      {m|│}   {w|◑} nightly-report                           {m|now}     {m|↻} every 6h
                              {m|│}
 {t| N } nightly-report       {m|now} {m|│} {m|Scheduled 2}
     {w|◑}{m| Working}                {m|│} {b|❯} {m|◌} {b|digest}                                {m|6d ago}
                              {m|│}   {m|◌} nightly-report                        {m|6d ago}
                              {m|│}
                              {m|│} {m|Done 1}
                              {m|│}   {m|✓} hello                                 {m|7d ago}
                              {m|│}
                              {m|│} {m|Stopped 1}
                              {m|│}   {m|⊘} archive                               {m|7d ago}
                              {m|│}
                              {m|│} {m|Failed 1}
                              {m|│}   {f|✗} nightly-report                        {m|7d ago}
                              {m|│}
                              {m|│} {m|Recurring 2}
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
 {m|1 working · read 0s ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M26 chat-working

Note: Chat while a reply is working at 140x40: one working line where the reply will stand, with the bot, the word and the time. The composer stays open, so the footer drops Enter send while the reply is out.
Orca: Chat: your own message in a bordered bubble of at most 80 percent, the reply plain (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19)
Claude: Claude Code: one line with a glyph, a word and the elapsed time in the muted colour, where the reply will appear (research/claude-code-shapes.md, CC-06)

```frame id=M26 name=chat-working cols=140 rows=40 before=34-chat-working caret=34,35 light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 }{b|Chat}
{m|──────────────────────────────┬────────────────}{b|━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|hello · 5 messages · working · conversations/hello.jsonl}
                              {m|│}
 {t| A } archive                  {m|│} {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|what changed on main since yesterday? }
     {m|Run ended 7d ago}         {m|│} {m|  ada → hello · 25 Nov 21:02}
                              {m|│}
 {t| D } digest            {m|7d ago} {m|│} • Three merges: the lint fix, the changelog and the CI cache bump.
     {q|●}{m| Which channel?}         {m|│} {m|  hello · 25 Nov 21:03}
                              {m|│}
{b|▌}{t| H } {b|hello}             {m|7d ago} {m|│} {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|@digest summarize the open review threads }
{b|▌}    {q|●}{m| Ship the release?}      {m|│} {m|  ada → digest · 25 Nov 21:04}
                              {m|│}
 {t| N } nightly-report           {m|│} • Two threads wait on you: the release notes and the cache key.
     {f|✗}{m| Run failed 7d ago}      {m|│} {m|  digest · 25 Nov 21:04}
                              {m|│}
                              {m|│} {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|is the release ready? }
                              {m|│} {m|  ada → hello · 21:20}
                              {m|│}
                              {m|│} {w|◑ }{m|hello is working… 0s}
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
                              {m|│} {q|● }{m|hello asks: }Ship the release?{m| · Alt+2 → inbox}
                              {m|│} {m|────────────────────────────────────────────────────────────────────────────────────────────────── hello ──}
                              {m|│} {b|❯}
                              {m|│} {m|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Activity read 2m ago}
 {m|type message · ↑↓ history · Bksp delete · Esc leave · Ctrl+U clear}
 {m|Ctrl+J new line · ←→ Home End move · Ctrl+C leave · Ctrl+D exit}
```

### M27 routines-empty

Note: Empty Routines at 140x40: the title and the two lines that say what a routine is, where the first row would stand.
Orca: No matching Orca screen
Claude: Claude Code: the start screen is a few plain lines at the top left with the input at the bottom, no centred card (research/claude-code-shapes.md, CC-15)

```frame id=M27 name=routines-empty cols=140 rows=40 before=14-routines-empty caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox} (2)   {m|3 }{b|Routines}   {m|4 Chat}
{m|──────────────────────────────┬───}{b|━━━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {b|No routine yet}
                              {m|│} {m|A routine is the four-part block in a BOT.md: what it does,}
 {t| A } archive                  {m|│} {m|when it starts, whether it acts or tells, and when it is done.}
     {m|Run ended 7d ago}         {m|│}
                              {m|│}
 {t| D } digest            {m|7d ago} {m|│}
     {q|●}{m| Which channel?}         {m|│}
                              {m|│}
 {t| H } hello             {m|7d ago} {m|│}
     {q|●}{m| Ship the release?}      {m|│}
                              {m|│}
 {t| N } nightly-report           {m|│}
     {f|✗}{m| Run failed 7d ago}      {m|│}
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
 {m|Activity read 2m ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M28 activity-empty-100

Note: Empty Activity at 100x30: the same lines and every bot of the compact bots block under them, since all four fit.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70). Avatar tile: the initial on sky blue when a bot has no picture (src/shared/bots/bot-avatar-fallback.ts:11-13 and bot-avatar-color.ts:6)
Claude: Claude Code: the start screen is a few plain lines at the top left with the input at the bottom, no centred card (research/claude-code-shapes.md, CC-15)

```frame id=M28 name=activity-empty-100 cols=100 rows=30 before=none caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}                                       {m|4 bots}
{m|───────}{b|━━━━━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────────────}
 {b|No items yet}
 {m|When a bot takes on something for you, it shows up here}
 {m|with what it is doing and what it needs from you.}

 {m|Bots 4}

 {t| A } archive
     {m|Run ended 7d ago}

 {t| D } digest            {m|7d ago}
     {q|●}{m| Which channel?}

 {t| H } hello             {m|7d ago}
     {q|●}{m| Ship the release?}

 {t| N } nightly-report
     {f|✗}{m| Run failed 7d ago}








 {m|Activity read 0s ago}                                               {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M29 first-run-mascot

Note: DECLINED: the first-run card of version 2 with the A1 mascot at its right. The operator left the mascot out on 2026-12-02, so this frame is a record of version 2 and nothing builds it.
Orca: First bot card: three mascots, Your AI teammate and one button (src/renderer/src/components/bots/SidebarBotsEmptyState.tsx:39-57)

```frame id=M29 name=first-run-mascot cols=140 rows=40 before=16-first-run caret=none light=no
 {b|bots}   {d|1 }{b|Activity}   {d|2 Inbox}   {d|3 Routines}   {d|4 Chat}                                                                                   {d|0 bots}
{d|────────}{b|━━━━━━━━━━}{d|──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}








                          {d|╭─ }{b|Your AI teammate} {d|───────────────────────────────────────────────────────────────────╮}
                          {d|│} {b|No bot in this repository yet.}                                                       {d|│}
                          {d|│}                                                                    {#b3dbf4/#b0d8f1|▀}{#b1d9f2/#b9e2fb|▀}{#b3dbf4/#b6def6|▀}{#bee7ff/#81a1b7|▀}{#bde6ff/#4e667b|▀}{#b0d7f0/#364b61|▀}{#a7cde5/#2e4258|▀}{#abd1e9/#30445a|▀}{#b8e1f9/#3f566c|▀}{#bfe9ff/#6e8ba0|▀}{#b4ddf6/#b0d7ee|▀}{#b1d9f2/#b9e2fb|▀}{#b3dbf4/#b1d9f2|▀}{#b3dbf4/#b3dbf4|▀▀▀}  {d|│}
                          {d|│} {d|✓}  bots CLI       {d|answered the status read}                         {#bde7ff/#8caec3|▀}{#9abdd4/#203348|▀}{#384d62/#1e334d|▀}{#192b43/#2f4661|▀}{#20364f/#2e4660|▀}{#283f59/#2c435d|▀}{#2a415c/#2c435d|▀}{#283f5a/#2a425c|▀}{#213752/#2a415c|▀}{#162942/#2a435e|▀}{#2f4458/#152a45|▀}{#9dc1d7/#1d3045|▀}{#bbe4fc/#a4cae2|▀}{#b1d8f2/#b7e0f8|▀}{#b3dbf4/#b2daf3|▀}{#b3dbf4/#b3dbf4|▀}  {d|│}
                          {d|│} {d|◌}  status index   {d|not built yet}                                    {#203248/#223852|▀}{#223953/#223a55|▀}{#2b435d/#1e344d|▀}{#1e3754/#4c5b68|▀}{#213957/#465563|▀}{#2b425d/#1b324e|▀}{#29405b/#28405a|▀}{#283f5a/#2b415a|▀}{#283f5a/#243b57|▀}{#20364f/#3a4b5c|▀}{#b3b3a9/#fdf2d8|▀}{#b5b0a1/#fffff3|▀}{#4f6577/#82827e|▀}{#bbe5fc/#83a8c3|▀}{#b2d9f2/#bee7fe|▀}{#b3dbf4/#b1d9f2|▀}  {d|│}
                          {d|│}                   {d|run  }{b|bots status --rebuild}                       {#1f3753/#0e2746|▀}{#2b3e54/#979995|▀}{#bfbdaf/#ffffec|▀}{#fff8de/#fbf4dd|▀}{#ffffe4/#c5c3b8|▀}{#a4a49c/#e6e3d0|▀}{#162d48/#abaca3|▀}{#1e3653/#4b5966|▀}{#0d2848/#57626b|▀}{#56626c/#d2cebe|▀}{#d4cfc0/#e1dcca|▀}{#536373/#1d324a|▀}{#b6b0a2/#dfdac9|▀}{#596f80/#aba99e|▀}{#bae5fd/#8eb4ce|▀}{#b1d9f2/#bce4fd|▀}  {d|│}
                          {d|│} {d|◌}  bot            {d|none installed}                                   {#0b2342/#172d48|▀}{#a1a19b/#283b51|▀}{#ffffea/#ccc9b9|▀}{#fdf4db/#fffee8|▀}{#2f4258/#a3a6a1|▀}{#465667/#a2a49f|▀}{#ffffef/#fcf8e1|▀}{#e5dec9/#f8efd8|▀}{#6d7478/#f3ead4|▀}{#e1dbc9/#fff5dc|▀}{#fffce3/#fef3dc|▀}{#f2e9d4/#fef3db|▀}{#fffee5/#ffffeb|▀}{#d1c8b5/#b9b3a4|▀}{#7491a6/#7494ac|▀}{#bfe9ff/#bfe8fd|▀}  {d|│}
                          {d|│}                   {d|run  }{b|/bots:create  }{d|to write the first one}        {#192d47/#192e49|▀}{#172d47/#172d48|▀}{#d9d2c0/#bfbaac|▀}{#fffbe3/#fffde1|▀}{#fffbe1/#fffbe1|▀}{#ffffe4/#fcf3db|▀}{#fef3db/#fef4dc|▀}{#fff5dd/#fef4dc|▀}{#fff6de/#fef4dc|▀}{#fef4dc/#fef4dc|▀}{#fdf3db/#fdf4dc|▀}{#fcf5de/#fdf7de|▀}{#f4efd9/#545e68|▀}{#444d54/#092341|▀}{#86a9c2/#24384d|▀}{#c2ecff/#8daec4|▀}  {d|│}
                          {d|│}                                                                    {#192c46/#122945|▀}{#142a44/#1c3a5f|▀}{#213853/#1e4068|▀}{#42586d/#103663|▀}{#8e9391/#142a46|▀}{#f9f3db/#eee2ca|▀}{#fdf4dc/#fff9e0|▀}{#fdf4dc/#fff4da|▀}{#fef4dc/#fff5db|▀▀}{#fbf2db/#fcf1d9|▀}{#fefce3/#ffffe7|▀}{#656f76/#a7a69c|▀}{#0d294a/#000e27|▀}{#1b3450/#0d213a|▀}{#24384d/#06162b|▀}  {d|│}
                          {d|│} {b|bots setup }{d|sets up this repository and its first bot.}              {#2f5074/#abd3ed|▀}{#315379/#abd2ec|▀}{#33557a/#abd3ed|▀}{#25466c/#aad1ea|▀}{#7e878b/#bbdff5|▀}{#f7f9e5/#b7ddf4|▀}{#f4f0dd/#b7dcf2|▀}{#f6f1de/#b7dcf3|▀▀▀}{#f3efdc/#b7dcf3|▀}{#f7fbeb/#b7ddf4|▀}{#989b96/#add3eb|▀}{#42596f/#b3dcf6|▀}{#678294/#c2ecff|▀}{#6b879c/#bfe9ff|▀}  {d|│}
                          {d|╰──────────────────────────────────────────────────────────────────────────────────────╯}

                            {d|The tabs fill in once a bot is installed.}

                            {d|1}  Activity   {d|A run appears here once a bot has run.}
                            {d|2}  Inbox      {d|A bot that needs an answer appears here.}
                            {d|3}  Routines   {d|What a bot does, when it starts and when it is done.}
                            {d|4}  Chat       {d|Write to a bot and read its reply.}









 {d|0 working · read 0s ago}
 Alt+1..4 {d|tabs · }[ ] {d|cycle · }↑↓ jk {d|select · }PgUp/PgDn {d|page}
 {d|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M30 floor-24x8-approval

Note: Approval at the 24x8 floor: under 6 body rows the panel drops its rule, its title and its blank rows so that the question and the replies show.
Orca: Approval card: one card per ask, a title, the request and the replies as rows of one group (mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-44)
Claude: Claude Code: a rule across the pane, a bold title, the request, numbered answers with the mark on the chosen one and a muted hint (research/claude-code-shapes.md, CC-11 and CC-12)

```frame id=M30 name=floor-24x8-approval cols=24 rows=8 before=none caret=none light=no
 {m|1}  {m|2 }{b|Inbox (2)}  {m|3}  {m|4}
{m|───}{b|━━━━━━━━━━━━━}{m|────────}
 {b|Ship the release?}
 {b|❯ }{m|1. }{b|Approve once}
 {m|↓2}
 {m|Activity read 2m ago}
 {m|n deny · Esc close}
 {m|Ctrl+D exit}
```

### M31 inbox-100

Note: Inbox at 100x30: no sidebar, the list in 49 columns with the approval selected and its detail text beside it.
Orca: Needs you group: approvals first, then questions, a glyph and the ask on one line (src/renderer/src/components/bots/BotNeedsYouSection.tsx:1-3 and BotNeedRow.tsx:63-180)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M31 name=inbox-100 cols=100 rows=30 before=none caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox (2)}   {m|3 Routines}   {m|4 Chat}                                       {m|4 bots}
{m|────────────────────}{b|━━━━━━━━━━━━━}{m|───────────────────────────────────────────────────────────────────}
 {m|2 need you · 1 expired}                              {t| H } {b|hello}  {m|Wants your approval}

 {m|Permission needed 1}                                 {b|Ship the release?}
 {b|❯} {q|●} {b|Ship the release?}                      {m|7d ago}
     {m|hello}                                           {m|asked 7d ago · 25 Nov 21:12}
                                                     {m|expires in 20h · 3 Dec 18:00}
 {m|Waiting for you 1}
   {q|●} Which channel?                         {m|7d ago}   {m|Enter answers it.}
     {m|digest}

 {m|Expired 1}
     {m|Delete the old runs?}                   {m|7d ago}
     {m|archive}

     {m|Expired items stay listed and cannot be}
     {m|answered.}









 {m|Activity read 2m ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page · Enter open}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M32 colour-256

Note: Activity at 140x40 in the 256-colour look: the state marks and the tile use the 256-colour tier.
Orca: Identity: monochrome and quiet, colour only for state (docs/STYLEGUIDE.md:5)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M32 name=colour-256 cols=140 rows=40 before=05-activity-rows caret=none light=no
 {b|bots}   {m5|1 }{b|Activity}   {m5|2 Inbox} (2)   {m5|3 Routines}   {m5|4 Chat}
{m5|───────}{b|━━━━━━━━━━━━}{m5|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m5|Bots 4}                       {m5|│} {m5|2 need you · 1 working · 1 failed}                  {t5| H } {b|hello}  {q5|● }{m5|1 needs you}
                              {m5|│}
 {t5| A } archive                  {m5|│} {m5|Needs you 2}                                        Ship the release?
     {m5|Run ended 7d ago}         {m5|│} {b|❯} {q5|●} {b|hello}                                 {m5|7d ago}   {m5|Wants your approval · Alt+2 → inbox}
                              {m5|│}     {m5|Ship the release?}
 {t5| D } digest            {m5|7d ago} {m5|│}   {q5|●} digest                                {m5|7d ago}   {m5|asked 7d ago · 25 Nov 21:12}
     {q5|●}{m5| Which channel?}         {m5|│}     {m5|Which channel?}                                 {m5|by ada · skilled-scratch/hello}
                              {m5|│}
{b|▌}{t5| H } {b|hello}             {m5|7d ago} {m5|│} {m5|Working 1}                                          {m5|Activity 1}
{b|▌}    {q5|●}{m5| Ship the release?}      {m5|│}   {w5|◑} nightly-report                           {m5|now}     {m5|✓} Done{m5| · 7d ago}
                              {m5|│}
 {t5| N } nightly-report       {m5|now} {m5|│} {m5|Scheduled 2}
     {w5|◑}{m5| Working}                {m5|│}   {m5|◌} digest                                {m5|6d ago}
                              {m5|│}   {m5|◌} nightly-report                        {m5|6d ago}
                              {m5|│}
                              {m5|│} {m5|Done 1}
                              {m5|│}   {m5|✓} hello                                 {m5|7d ago}
                              {m5|│}
                              {m5|│} {m5|Stopped 1}
                              {m5|│}   {m5|⊘} archive                               {m5|7d ago}
                              {m5|│}
                              {m5|│} {m5|Failed 1}
                              {m5|│}   {f5|✗} nightly-report                        {m5|7d ago}
                              {m5|│}
                              {m5|│} {m5|Recurring 2}
                              {m5|│}   {m5|↻} digest                              {m5|every 6h}
                              {m5|│}   {m5|↻} nightly-report                   {m5|daily 02:00}
                              {m5|│}
                              {m5|│}
                              {m5|│}
                              {m5|│}
                              {m5|│}
                              {m5|│}
                              {m5|│}
                              {m5|│}
 {m5|1 working · read 0s ago}
 {m5|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m5|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M33 no-sidebar

Note: WEIGHED: the list and the detail text without a sidebar at 140x40, the list at 76 columns. The layout was weighed against the sidebar and not chosen.
Orca: Activity section: muted heading with its count, then icon, title, age at the right and a second line (src/renderer/src/components/bots/ActivitySection.tsx:30-50 and ActivityRowButton.tsx:18-60)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M33 name=no-sidebar cols=140 rows=40 before=05-activity-rows caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}                                                                               {m|4 bots}
{m|───────}{b|━━━━━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|2 need you · 1 working · 1 failed}                                              {t| H } {b|hello}  {q|● }{m|1 needs you}

 {m|Needs you 2}                                                                    Ship the release?
 {b|❯} {q|●} {b|hello}                                                             {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
     {m|Ship the release?}
   {q|●} digest                                                            {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {m|Which channel?}                                                             {m|by ada · skilled-scratch/hello}

 {m|Working 1}                                                                      {m|Activity 1}
   {w|◑} nightly-report                                                       {m|now}     {m|✓} Done{m| · 7d ago}

 {m|Scheduled 2}
   {m|◌} digest                                                            {m|6d ago}
   {m|◌} nightly-report                                                    {m|6d ago}

 {m|Done 1}
   {m|✓} hello                                                             {m|7d ago}

 {m|Stopped 1}
   {m|⊘} archive                                                           {m|7d ago}

 {m|Failed 1}
   {f|✗} nightly-report                                                    {m|7d ago}

 {m|Recurring 2}
   {m|↻} digest                                                          {m|every 6h}
   {m|↻} nightly-report                                               {m|daily 02:00}








 {m|1 working · read 0s ago}                                                                                       {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M34 overlay-grant

Note: Grant confirmation at 140x40: the second reply is selected, the grant and the confirming question stand under the replies and the last line says that nothing is written yet.
Orca: Approval card: one card per ask, a title, the request and the replies as rows of one group (mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-44)
Claude: Claude Code: a rule across the pane, a bold title, the request, numbered answers with the mark on the chosen one and a muted hint (research/claude-code-shapes.md, CC-11 and CC-12)

```frame id=M34 name=overlay-grant cols=140 rows=40 before=47-overlay-grant-confirm caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox (2)}   {m|3 Routines}   {m|4 Chat}
{m|────────────────────}{b|━━━━━━━━━━┯━━}{m|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 need you · 1 expired}
                              {m|│}
 {t| A } archive                  {m|│} {m|Permission needed 1}
     {m|Run ended 7d ago}         {m|│}   {q|●} {b|Ship the release?}                     {m|7d ago}
                              {m|│}     {m|hello}
 {t| D } digest            {m|7d ago} {m|│}
     {q|●}{m| Which channel?}         {m|│} {m|Waiting for you 1}
                              {m|│}   {q|●} Which channel?                        {m|7d ago}
{b|▌}{t| H } {b|hello}             {m|7d ago} {m|│}     {m|digest}
{b|▌}    {q|●}{m| Ship the release?}      {m|│}
                              {m|│} {m|Expired 1}
 {t| N } nightly-report           {m|│}     {m|Delete the old runs?}                  {m|7d ago}
     {f|✗}{m| Run failed 7d ago}      {m|│}     {m|archive}
                              {m|│}
                              {m|│}     {m|Expired items stay listed and cannot be}
                              {m|│}     {m|answered.}
                              {m|│}
                              {m|│}
                              {m|│}
                              {m|│}
                              {m|│} {b|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
                              {m|│} {b|Permission needed}{m|  hello · 7d ago}
                              {m|│}
                              {m|│} Ship the release?
                              {m|│}
                              {m|│}   {m|1. }Approve once
                              {m|│} {b|❯ }{m|2. }{b|Approve and stop asking for post from hello until 22:20}
                              {m|│}   {m|3. }Deny
                              {m|│}   {m|4. }Type an answer…
                              {m|│}
                              {m|│} Approve this and stop asking for post from hello until 22:20?
                              {m|│} {m|post · asks because of its kind}
                              {m|│}
                              {m|│} {m|waiting for Enter · nothing is written yet}
                              {m|│}
 {m|Activity read 2m ago}
 {m|Enter confirm · Esc back}
 {m|PgUp/PgDn page · Ctrl+C close · Ctrl+D exit}
```

### M35 wide-120

Note: Activity at 120x40: no sidebar, the list at 59 columns and the detail text beside it, with the bot count at the right of the top bar.
Orca: Activity section: muted heading with its count, then icon, title, age at the right and a second line (src/renderer/src/components/bots/ActivitySection.tsx:30-50 and ActivityRowButton.tsx:18-60)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M35 name=wide-120 cols=120 rows=40 before=none caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}                                                           {m|4 bots}
{m|───────}{b|━━━━━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|2 need you · 1 working · 1 failed}                             {t| H } {b|hello}  {q|● }{m|1 needs you}

 {m|Needs you 2}                                                   Ship the release?
 {b|❯} {q|●} {b|hello}                                            {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
     {m|Ship the release?}
   {q|●} digest                                           {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {m|Which channel?}                                            {m|by ada · skilled-scratch/hello}

 {m|Working 1}                                                     {m|Activity 1}
   {w|◑} nightly-report                                      {m|now}     {m|✓} Done{m| · 7d ago}

 {m|Scheduled 2}
   {m|◌} digest                                           {m|6d ago}
   {m|◌} nightly-report                                   {m|6d ago}

 {m|Done 1}
   {m|✓} hello                                            {m|7d ago}

 {m|Stopped 1}
   {m|⊘} archive                                          {m|7d ago}

 {m|Failed 1}
   {f|✗} nightly-report                                   {m|7d ago}

 {m|Recurring 2}
   {m|↻} digest                                         {m|every 6h}
   {m|↻} nightly-report                              {m|daily 02:00}








 {m|1 working · read 0s ago}                                                                   {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M36 colour-16

Note: Activity at 140x40 in the 16-colour look: the marks use yellow and red and the tile falls back to bold text.
Orca: Identity: monochrome and quiet, colour only for state (docs/STYLEGUIDE.md:5)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M36 name=colour-16 cols=140 rows=40 before=05-activity-rows caret=none light=no
 {b|bots}   {d|1 }{b|Activity}   {d|2 Inbox} (2)   {d|3 Routines}   {d|4 Chat}
{d|───────}{b|━━━━━━━━━━━━}{d|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {d|Bots 4}                       {d|│} {d|2 need you · 1 working · 1 failed}                  {b|[H]} {b|hello}  {Y|● }{d|1 needs you}
                              {d|│}
 {b|[A]} archive                  {d|│} {d|Needs you 2}                                        Ship the release?
     {d|Run ended 7d ago}         {d|│} {b|❯} {Y|●} {b|hello}                                 {d|7d ago}   {d|Wants your approval · Alt+2 → inbox}
                              {d|│}     {d|Ship the release?}
 {b|[D]} digest            {d|7d ago} {d|│}   {Y|●} digest                                {d|7d ago}   {d|asked 7d ago · 25 Nov 21:12}
     {Y|●}{d| Which channel?}         {d|│}     {d|Which channel?}                                 {d|by ada · skilled-scratch/hello}
                              {d|│}
{b|▌[H]} {b|hello}             {d|7d ago} {d|│} {d|Working 1}                                          {d|Activity 1}
{b|▌}    {Y|●}{d| Ship the release?}      {d|│}   {y|◑} nightly-report                           {d|now}     {d|✓} Done{d| · 7d ago}
                              {d|│}
 {b|[N]} nightly-report       {d|now} {d|│} {d|Scheduled 2}
     {y|◑}{d| Working}                {d|│}   {d|◌} digest                                {d|6d ago}
                              {d|│}   {d|◌} nightly-report                        {d|6d ago}
                              {d|│}
                              {d|│} {d|Done 1}
                              {d|│}   {d|✓} hello                                 {d|7d ago}
                              {d|│}
                              {d|│} {d|Stopped 1}
                              {d|│}   {d|⊘} archive                               {d|7d ago}
                              {d|│}
                              {d|│} {d|Failed 1}
                              {d|│}   {r|✗} nightly-report                        {d|7d ago}
                              {d|│}
                              {d|│} {d|Recurring 2}
                              {d|│}   {d|↻} digest                              {d|every 6h}
                              {d|│}   {d|↻} nightly-report                   {d|daily 02:00}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
 {d|1 working · read 0s ago}
 {d|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {d|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M37 phone-activity

Note: Phone portrait at 46x36: the list with as many blank rows between groups as fit, from the top, then the selected row as four lines of text under one rule above the status row.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M37 name=phone-activity cols=46 rows=36 before=none caret=none light=no
 {m|1 }{b|Activity}  {b|2}  {m|3}  {m|4}                   {m|4 bots}
{b|━━━━━━━━━━━━}{m|──────────────────────────────────}
 {m|2 need you · 1 working · 1 failed}

 {m|Needs you 2}
 {b|❯} {q|●} {b|hello}                             {m|7d ago}
     {m|Ship the release?}
   {q|●} digest                            {m|7d ago}
     {m|Which channel?}

 {m|Working 1}
   {w|◑} nightly-report                       {m|now}

 {m|Scheduled 2}
   {m|◌} digest                            {m|6d ago}
   {m|◌} nightly-report                    {m|6d ago}

 {m|Done 1}
   {m|✓} hello                             {m|7d ago}
 {m|Stopped 1}
   {m|⊘} archive                           {m|7d ago}
 {m|Failed 1}
   {f|✗} nightly-report                    {m|7d ago}
 {m|Recurring 2}
   {m|↻} digest                          {m|every 6h}
   {m|↻} nightly-report               {m|daily 02:00}

 {m|────────────────────────────────────────────}
 {b|hello}{m|  needs you · 7d ago}
 {q|● }Ship the release?
 {m|Wants your approval · Alt+2 → inbox}
 {m|by ada · 25 Nov 21:12}

                 {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select}
 {m|? help · Ctrl+C exit · Ctrl+D exit}
```

### M38 phone-inbox

Note: Phone portrait at 46x36: the Inbox with the selected ask repeated under the rule.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M38 name=phone-inbox cols=46 rows=36 before=none caret=none light=no
 {m|1}  {m|2 }{b|Inbox (2)}  {m|3}  {m|4}                  {m|4 bots}
{m|───}{b|━━━━━━━━━━━━━}{m|──────────────────────────────}
 {m|2 need you · 1 expired}

 {m|Permission needed 1}
 {b|❯} {q|●} {b|Ship the release?}                 {m|7d ago}
     {m|hello}

 {m|Waiting for you 1}
   {q|●} Which channel?                    {m|7d ago}
     {m|digest}

 {m|Expired 1}
     {m|Delete the old runs?}              {m|7d ago}
     {m|archive}

     {m|Expired items stay listed and cannot be}
     {m|answered.}









 {m|────────────────────────────────────────────}
 {b|hello}{m|  Wants your approval}
 Ship the release?
 {m|expires in 20h · 3 Dec 18:00}
 {m|Enter answers it.}

 {m|Activity read 2m ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select}
 {m|? help · Ctrl+C exit · Ctrl+D exit}
```

### M39 phone-routines

Note: Phone portrait at 46x36: the routines with the selected one under the rule.
Orca: Upcoming: failed first, then running, then soonest, one line each with the next time at its end (src/renderer/src/components/bots/BotUpcomingSection.tsx:1-4 and bot-upcoming-copy.ts:42-67)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M39 name=phone-routines cols=46 rows=36 before=none caret=none light=no
 {m|1}  {b|2}  {m|3 }{b|Routines}  {m|4}                   {m|4 bots}
{m|──────}{b|━━━━━━━━━━━━}{m|────────────────────────────}
 {m|2 routines}

 {b|❯} {m|✓} {b|digest}                          {m|every 6h}
     {m|tell · until the digest is sent}
     {m|next in 2h · 3 Dec 00:15}
     {m|enabled · last run completed}

   {f|✗} nightly-report               {m|daily 02:00}
     {m|act · until the report is filed}
     {m|next in 4h · 3 Dec 02:00}
     {m|enabled · last run failed}














 {m|────────────────────────────────────────────}
 {b|digest}{m|  every 6h}
 the morning digest
 {m|next in 2h · 3 Dec 00:15}
 {m|last run completed 3h ago · 18:15}

                 {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select}
 {m|? help · Ctrl+C exit · Ctrl+D exit}
```

### M40 phone-chat

Note: Phone portrait at 46x36: the conversation in the full width, the folded ask and the composer between its rules.
Orca: Chat: your own message in a bordered bubble of at most 80 percent, the reply plain (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19). Folded ask: one line above the composer (mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx:19)
Claude: Claude Code: the operator turn is a band behind its own text with the mark before it, the reply is plain text after a mark with a two column hang, one blank line between turns and a muted line of metadata after it (research/claude-code-shapes.md, CC-01 to CC-05)

```frame id=M40 name=phone-chat cols=46 rows=36 before=none caret=none light=no
 {m|1}  {b|2}  {m|3}  {m|4 }{b|Chat}                       {m|4 bots}
{m|─────────}{b|━━━━━━━━}{m|─────────────────────────────}
 {m|hello · 4 messages}












 {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|what changed on main since yesterday? }
 {m|  ada → hello · 25 Nov 21:02}

 • Three merges: the lint fix, the changelog
   and the CI cache bump.
 {m|  hello · 25 Nov 21:03}

 {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|@digest summarize the open review threads }
 {m|  ada → digest · 25 Nov 21:04}

 • Two threads wait on you: the release notes
   and the cache key.
 {m|  digest · 25 Nov 21:04}

 {q|● }{m|hello asks: }Ship the release?
 {m|────────────────────────────────────────────}
 {m|❯} {m|Enter to type}
 {m|────────────────────────────────────────────}
                 {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ scroll}
 {m|? help · b bot · Ctrl+C exit · Ctrl+D exit}
```

### M41 phone-approval

Note: Phone portrait at 46x36: the approval under one rule at the bottom, its title and facts on one line and every reply on its own row.
Orca: Approval card: one card per ask, a title, the request and the replies as rows of one group (mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-44)
Claude: Claude Code: a rule across the pane, a bold title, the request, numbered answers with the mark on the chosen one and a muted hint (research/claude-code-shapes.md, CC-11 and CC-12)

```frame id=M41 name=phone-approval cols=46 rows=36 before=none caret=none light=no
 {m|1}  {m|2 }{b|Inbox (2)}  {m|3}  {m|4}                  {m|4 bots}
{m|───}{b|━━━━━━━━━━━━━}{m|──────────────────────────────}
 {m|2 need you · 1 expired}

 {m|Permission needed 1}
   {q|●} {b|Ship the release?}                 {m|7d ago}
     {m|hello}

 {m|Waiting for you 1}
   {q|●} Which channel?                    {m|7d ago}
     {m|digest}

 {m|Expired 1}
     {m|Delete the old runs?}              {m|7d ago}
     {m|archive}

     {m|Expired items stay listed and cannot be}
     {m|answered.}






 {b|────────────────────────────────────────────}
 {b|Permission needed}{m|  hello · 7d ago}

 Ship the release?

   {m|1. }Approve once
   {m|2. }Deny
   {m|3. }Type an answer…

 {m|Activity read 2m ago}
 {m|↑↓ move · 1-9 pick · t type · Esc close}
 {m|Enter pick · Ctrl+C close · Ctrl+D exit}
```

### M42 phone-empty

Note: Phone portrait at 46x36: the empty Activity tab.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70)
Claude: Claude Code: the start screen is a few plain lines at the top left with the input at the bottom, no centred card (research/claude-code-shapes.md, CC-15)

```frame id=M42 name=phone-empty cols=46 rows=36 before=none caret=none light=no
 {m|1 }{b|Activity}  {m|2}  {m|3}  {m|4}                   {m|4 bots}
{b|━━━━━━━━━━━━}{m|──────────────────────────────────}
 {b|No items yet}
 {m|When a bot takes on something for you, it}
 {m|shows up here with what it is doing and}
 {m|what it needs from you.}



























 {m|Activity read 0s ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select}
 {m|? help · Ctrl+C exit · Ctrl+D exit}
```

### M43 phone-wide-activity

Note: Phone landscape at 92x12: seven body rows and no detail.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M43 name=phone-wide-activity cols=92 rows=12 before=none caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}                               {m|4 bots}
{m|───────}{b|━━━━━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────}
 {m|2 need you · 1 working · 1 failed}
 {m|Needs you 2}
 {b|❯} {q|●} {b|hello}                                                                           {m|7d ago}
     {m|Ship the release?}
   {q|●} digest                                                                          {m|7d ago}
     {m|Which channel?}

 {m|1 working · read 0s ago}                                       {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M44 phone-wide-inbox

Note: Phone landscape at 92x12: the Inbox without a detail.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M44 name=phone-wide-inbox cols=92 rows=12 before=none caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox (2)}   {m|3 Routines}   {m|4 Chat}                               {m|4 bots}
{m|────────────────────}{b|━━━━━━━━━━━━━}{m|───────────────────────────────────────────────────────────}
 {m|2 need you · 1 expired}
 {m|Permission needed 1}
 {b|❯} {q|●} {b|Ship the release?}                                                               {m|7d ago}
     {m|hello}
 {m|Waiting for you 1}
   {q|●} Which channel?                                                                  {m|7d ago}
     {m|digest}
 {m|Activity read 2m ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page · Enter open}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M45 phone-wide-routines

Note: Phone landscape at 92x12: the first routine in full and two lines of the second under it.
Orca: Upcoming: failed first, then running, then soonest, one line each with the next time at its end (src/renderer/src/components/bots/BotUpcomingSection.tsx:1-4 and bot-upcoming-copy.ts:42-67)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M45 name=phone-wide-routines cols=92 rows=12 before=none caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox} (2)   {m|3 }{b|Routines}   {m|4 Chat}                               {m|4 bots}
{m|──────────────────────────────────}{b|━━━━━━━━━━━━}{m|──────────────────────────────────────────────}
 {m|2 routines}
 {b|❯} {m|✓} {b|digest}                                                                        {m|every 6h}
     {m|tell · until the digest is sent}
     {m|next in 2h · 3 Dec 00:15}
     {m|enabled · last run completed}
   {f|✗} nightly-report                                                             {m|daily 02:00}
     {m|act · until the report is filed}
 {m|Activity read 2m ago}                                          {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M46 phone-wide-chat

Note: Phone landscape at 92x12: the newest turn and, under 8 body rows, a composer of one bare row.
Orca: Chat: your own message in a bordered bubble of at most 80 percent, the reply plain (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19)
Claude: Claude Code: the operator turn is a band behind its own text with the mark before it, the reply is plain text after a mark with a two column hang, one blank line between turns and a muted line of metadata after it (research/claude-code-shapes.md, CC-01 to CC-05)

```frame id=M46 name=phone-wide-chat cols=92 rows=12 before=none caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 }{b|Chat}                               {m|4 bots}
{m|───────────────────────────────────────────────}{b|━━━━━━━━}{m|─────────────────────────────────────}
 {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|@digest summarize the open review threads }
 {m|  ada → digest · 25 Nov 21:04}

 • Two threads wait on you: the release notes and the cache key.
 {m|  digest · 25 Nov 21:04}

 {m|❯} {m|Enter to type}
 {m|Activity read 2m ago}                                          {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page · Enter type}
 {m|/ commands · ? help · b bot · Ctrl+C exit · Ctrl+D exit}
```

### M47 phone-wide-approval

Note: Phone landscape at 92x12: the approval drops its title before anything else, so its facts stand after the question and every reply shows.
Orca: Approval card: one card per ask, a title, the request and the replies as rows of one group (mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-44)
Claude: Claude Code: a rule across the pane, a bold title, the request, numbered answers with the mark on the chosen one and a muted hint (research/claude-code-shapes.md, CC-11 and CC-12)

```frame id=M47 name=phone-wide-approval cols=92 rows=12 before=none caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 }{b|Inbox (2)}   {m|3 Routines}   {m|4 Chat}                               {m|4 bots}
{m|────────────────────}{b|━━━━━━━━━━━━━}{m|───────────────────────────────────────────────────────────}

 {b|──────────────────────────────────────────────────────────────────────────────────────────}
 {b|Ship the release?}{m|  hello · 7d ago}

   {m|1. }Approve once
   {m|2. }Deny
   {m|3. }Type an answer…
 {m|Activity read 2m ago}
 {m|↑↓ move · 1-9 pick · t type · n deny · y approve once · Esc close}
 {m|Enter pick · PgUp/PgDn page · Ctrl+C close · Ctrl+D exit}
```

### M48 phone-wide-empty

Note: Phone landscape at 92x12: the empty Activity tab.
Orca: Mobile row: one line, a second line only for Needs you and Waiting (mobile/src/bots/items/MobileBotItemRow.tsx:64-70)
Claude: Claude Code: the start screen is a few plain lines at the top left with the input at the bottom, no centred card (research/claude-code-shapes.md, CC-15)

```frame id=M48 name=phone-wide-empty cols=92 rows=12 before=none caret=none light=no
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox}   {m|3 Routines}   {m|4 Chat}                                   {m|4 bots}
{m|───────}{b|━━━━━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────}
 {b|No items yet}
 {m|When a bot takes on something for you, it shows up here}
 {m|with what it is doing and what it needs from you.}




 {m|Activity read 0s ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M49 keyboard-activity

Note: Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The selected row stays in view under its rule.
Orca: Phone terminal: the keyboard lifts the whole frame on the alternate screen, so the bottom rows stay (mobile/src/terminal/keyboard/terminal-keyboard-avoidance-lift.ts:9-35)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M49 name=keyboard-activity cols=46 rows=16 before=none caret=none light=no
   {m|⊘} archive                           {m|7d ago}
 {m|Failed 1}
   {f|✗} nightly-report                    {m|7d ago}
 {m|Recurring 2}
   {m|↻} digest                          {m|every 6h}
   {m|↻} nightly-report               {m|daily 02:00}

 {m|────────────────────────────────────────────}
 {b|hello}{m|  needs you · 7d ago}
 {q|● }Ship the release?
 {m|Wants your approval · Alt+2 → inbox}
 {m|by ada · 25 Nov 21:12}

                 {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select}
 {m|? help · Ctrl+C exit · Ctrl+D exit}
```

### M50 keyboard-inbox

Note: Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The selected ask stays in view under its rule.
Orca: Phone terminal: the keyboard lifts the whole frame on the alternate screen, so the bottom rows stay (mobile/src/terminal/keyboard/terminal-keyboard-avoidance-lift.ts:9-35)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M50 name=keyboard-inbox cols=46 rows=16 before=none caret=none light=no







 {m|────────────────────────────────────────────}
 {b|hello}{m|  Wants your approval}
 Ship the release?
 {m|expires in 20h · 3 Dec 18:00}
 {m|Enter answers it.}

 {m|Activity read 2m ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select}
 {m|? help · Ctrl+C exit · Ctrl+D exit}
```

### M51 keyboard-routines

Note: Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The selected routine stays in view under its rule.
Orca: Phone terminal: the keyboard lifts the whole frame on the alternate screen, so the bottom rows stay (mobile/src/terminal/keyboard/terminal-keyboard-avoidance-lift.ts:9-35)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M51 name=keyboard-routines cols=46 rows=16 before=none caret=none light=no







 {m|────────────────────────────────────────────}
 {b|digest}{m|  every 6h}
 the morning digest
 {m|next in 2h · 3 Dec 00:15}
 {m|last run completed 3h ago · 18:15}

                 {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select}
 {m|? help · Ctrl+C exit · Ctrl+D exit}
```

### M52 keyboard-chat

Note: Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The composer, the folded ask and the newest reply stay in view.
Orca: Phone terminal: the keyboard lifts the whole frame on the alternate screen, so the bottom rows stay (mobile/src/terminal/keyboard/terminal-keyboard-avoidance-lift.ts:9-35)
Claude: Claude Code: a rule above and under the prompt mark, no box, a muted hint line under it and a muted label at the right above it (research/claude-code-shapes.md, CC-09 and CC-10)

```frame id=M52 name=keyboard-chat cols=46 rows=16 before=none caret=3,11 light=no
 {m|  hello · 25 Nov 21:03}

 {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|@digest summarize the open review threads }
 {m|  ada → digest · 25 Nov 21:04}

 • Two threads wait on you: the release notes
   and the cache key.
 {m|  digest · 25 Nov 21:04}

 {q|● }{m|hello asks: }Ship the release?
 {m|────────────────────────────────────────────}
 {b|❯}   {m|Enter sends}
 {m|────────────────────────────────────────────}
                 {q|● }2 need you{m| · Alt+2 → inbox}
 {m|type message · Enter send · Esc leave}
 {m|Ctrl+J new line · Ctrl+C leave · Ctrl+D exit}
```

### M53 keyboard-approval

Note: Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The question and every reply stay in view.
Orca: Phone terminal: the keyboard lifts the whole frame on the alternate screen, so the bottom rows stay (mobile/src/terminal/keyboard/terminal-keyboard-avoidance-lift.ts:9-35)
Claude: Claude Code: a rule across the pane, a bold title, the request, numbered answers with the mark on the chosen one and a muted hint (research/claude-code-shapes.md, CC-11 and CC-12)

```frame id=M53 name=keyboard-approval cols=46 rows=16 before=none caret=none light=no




 {b|────────────────────────────────────────────}
 {b|Permission needed}{m|  hello · 7d ago}

 Ship the release?

   {m|1. }Approve once
   {m|2. }Deny
   {m|3. }Type an answer…

 {m|Activity read 2m ago}
 {m|↑↓ move · 1-9 pick · t type · Esc close}
 {m|Enter pick · Ctrl+C close · Ctrl+D exit}
```

### M54 chat-long

Note: A longer chat at 140x40: a list and a code line hang under the reply, a failed turn carries its mark and its word, and one blank line separates every turn.
Orca: Chat: the transcript scrolls from the top of its pane with the composer pinned under it (src/renderer/src/components/native-chat/NativeChatTranscriptViewport.tsx:59), your own message in a bordered bubble of at most 80 percent, the reply plain (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19). Folded ask: one line above the composer (mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx:19)
Claude: Claude Code: the operator turn is a band behind its own text with the mark before it, the reply is plain text after a mark with a two column hang, one blank line between turns and a muted line of metadata after it (research/claude-code-shapes.md, CC-01 to CC-05)

```frame id=M54 name=chat-long cols=140 rows=40 before=27-chat-rows caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 }{b|Chat}
{m|──────────────────────────────┬────────────────}{b|━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|hello · 6 messages · conversations/hello.jsonl}
                              {m|│}
 {t| A } archive                  {m|│} {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|what changed on main since yesterday? }
     {m|Run ended 7d ago}         {m|│} {m|  ada → hello · 25 Nov 21:02}
                              {m|│}
 {t| D } digest            {m|7d ago} {m|│} • Three merges landed on main:
     {q|●}{m| Which channel?}         {m|│}   - the lint fix, which also removes the two unused imports in the status reader
                              {m|│}   - the changelog for the release notes
{b|▌}{t| H } {b|hello}             {m|7d ago} {m|│}   - the CI cache bump
{b|▌}    {q|●}{m| Ship the release?}      {m|│}
                              {m|│}   The cache key is now:
 {t| N } nightly-report           {m|│}
     {f|✗}{m| Run failed 7d ago}      {m|│}     cargo-linux-v2-$CARGO_LOCK_HASH
                              {m|│}
                              {m|│}   The release is ready once the notes are approved.
                              {m|│} {m|  hello · 25 Nov 21:03}
                              {m|│}
                              {m|│} {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|@digest summarize the open review threads }
                              {m|│} {m|  ada → digest · 25 Nov 21:04}
                              {m|│}
                              {m|│} {f|✗ }failed: environment
                              {m|│} {m|  digest · 25 Nov 21:04}
                              {m|│}
                              {m|│} {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|@digest try again }
                              {m|│} {m|  ada → digest · 25 Nov 21:05}
                              {m|│}
                              {m|│} • Two threads wait on you: the release notes and the cache key.
                              {m|│} {m|  digest · 25 Nov 21:05}
                              {m|│}
                              {m|│}
                              {m|│}
                              {m|│} {q|● }{m|hello asks: }Ship the release?{m| · Alt+2 → inbox}
                              {m|│} {m|────────────────────────────────────────────────────────────────────────────────────────────────── hello ──}
                              {m|│} {m|❯} {m|Enter to type}
                              {m|│} {m|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Activity read 2m ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page · Enter type}
 {m|/ commands · ? help · b bot · Ctrl+C exit · Ctrl+D exit}
```

### M55 chat-light

Note: The same chat on a light terminal as this unit draws it: the band keeps its dark pair, readable and loud, because the app cannot know the background. M58 shows the pair of 005.
Orca: Chat: the transcript scrolls from the top of its pane with the composer pinned under it (src/renderer/src/components/native-chat/NativeChatTranscriptViewport.tsx:59), your own message in a bordered bubble of at most 80 percent, the reply plain (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19). Folded ask: one line above the composer (mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx:19)
Claude: Claude Code: the operator turn is a band behind its own text with the mark before it, the reply is plain text after a mark with a two column hang, one blank line between turns and a muted line of metadata after it (research/claude-code-shapes.md, CC-01 to CC-05)

```frame id=M55 name=chat-light cols=140 rows=40 before=27-chat-rows caret=none light=yes
 {b|bots}   {m|1 Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 }{b|Chat}
{m|──────────────────────────────┬────────────────}{b|━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|hello · 6 messages · conversations/hello.jsonl}
                              {m|│}
 {t| A } archive                  {m|│} {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|what changed on main since yesterday? }
     {m|Run ended 7d ago}         {m|│} {m|  ada → hello · 25 Nov 21:02}
                              {m|│}
 {t| D } digest            {m|7d ago} {m|│} • Three merges landed on main:
     {q|●}{m| Which channel?}         {m|│}   - the lint fix, which also removes the two unused imports in the status reader
                              {m|│}   - the changelog for the release notes
{b|▌}{t| H } {b|hello}             {m|7d ago} {m|│}   - the CI cache bump
{b|▌}    {q|●}{m| Ship the release?}      {m|│}
                              {m|│}   The cache key is now:
 {t| N } nightly-report           {m|│}
     {f|✗}{m| Run failed 7d ago}      {m|│}     cargo-linux-v2-$CARGO_LOCK_HASH
                              {m|│}
                              {m|│}   The release is ready once the notes are approved.
                              {m|│} {m|  hello · 25 Nov 21:03}
                              {m|│}
                              {m|│} {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|@digest summarize the open review threads }
                              {m|│} {m|  ada → digest · 25 Nov 21:04}
                              {m|│}
                              {m|│} {f|✗ }failed: environment
                              {m|│} {m|  digest · 25 Nov 21:04}
                              {m|│}
                              {m|│} {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|@digest try again }
                              {m|│} {m|  ada → digest · 25 Nov 21:05}
                              {m|│}
                              {m|│} • Two threads wait on you: the release notes and the cache key.
                              {m|│} {m|  digest · 25 Nov 21:05}
                              {m|│}
                              {m|│}
                              {m|│}
                              {m|│} {q|● }{m|hello asks: }Ship the release?{m| · Alt+2 → inbox}
                              {m|│} {m|────────────────────────────────────────────────────────────────────────────────────────────────── hello ──}
                              {m|│} {m|❯} {m|Enter to type}
                              {m|│} {m|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Activity read 2m ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page · Enter type}
 {m|/ commands · ? help · b bot · Ctrl+C exit · Ctrl+D exit}
```

### M56 routines-132

Note: Routines at 132x40, the narrowest width with the sidebar: the list at 48 columns and the detail text at 47, with the routine that failed selected, so its missed slot shows.
Orca: Upcoming: failed first, then running, then soonest, one line each with the next time at its end (src/renderer/src/components/bots/BotUpcomingSection.tsx:1-4 and bot-upcoming-copy.ts:42-67)
Claude: Claude Code: metadata is one muted weight, nested detail hangs under its line and nothing is boxed (research/claude-code-shapes.md, CC-05 and CC-08)

```frame id=M56 name=routines-132 cols=132 rows=40 before=none caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox} (2)   {m|3 }{b|Routines}   {m|4 Chat}
{m|──────────────────────────────┬───}{b|━━━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 routines}                                         {t| N } {b|nightly-report}  {m|daily 02:00}
                              {m|│}
 {t| A } archive                  {m|│}   {m|✓} digest                              {m|every 6h}   the nightly report
     {m|Run ended 7d ago}         {m|│}     {m|tell · until the digest is sent}                {m|act · until the report is filed}
                              {m|│}     {m|next in 2h · 3 Dec 00:15}
 {t| D } digest            {m|7d ago} {m|│}     {m|enabled · last run completed}                   {m|next in 4h · 3 Dec 02:00}
     {q|●}{m| Which channel?}         {m|│}                                                    {m|last run failed 12h ago · 09:12}
                              {m|│} {b|❯} {f|✗} {b|nightly-report}                   {m|daily 02:00}   {m|last fire 02:00 · caught up · 1 slot missed}
 {t| H } hello             {m|7d ago} {m|│}     {m|act · until the report is filed}                {m|enabled}
     {q|●}{m| Ship the release?}      {m|│}     {m|next in 4h · 3 Dec 02:00}
                              {m|│}     {m|enabled · last run failed}
{b|▌}{t| N } {b|nightly-report}           {m|│}
{b|▌}    {f|✗}{m| Run failed 12h ago}     {m|│}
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
 {m|Activity read 2m ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### M57 chat-mono

Note: Chat at 140x40 in the monochrome look: no band, so the muted mark alone opens an operator turn and the dot a reply, and every meaning still reads.
Orca: Chat: the transcript scrolls from the top of its pane with the composer pinned under it (src/renderer/src/components/native-chat/NativeChatTranscriptViewport.tsx:59), your own message in a bordered bubble of at most 80 percent, the reply plain (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19). Folded ask: one line above the composer (mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx:19)
Claude: Claude Code: the operator turn is a band behind its own text with the mark before it, the reply is plain text after a mark with a two column hang, one blank line between turns and a muted line of metadata after it (research/claude-code-shapes.md, CC-01 to CC-05)

```frame id=M57 name=chat-mono cols=140 rows=40 before=27-chat-rows caret=none light=no
 {b|bots}   {d|1 Activity}   {d|2 Inbox} (2)   {d|3 Routines}   {d|4 }{b|Chat}
{d|──────────────────────────────┬────────────────}{b|━━━━━━━━}{d|─────────────────────────────────────────────────────────────────────────────────────}
 {d|Bots 4}                       {d|│} {d|hello · 4 messages · conversations/hello.jsonl}
                              {d|│}
 {b|[A]} archive                  {d|│} {d|❯} what changed on main since yesterday?
     {d|Run ended 7d ago}         {d|│} {d|  ada → hello · 25 Nov 21:02}
                              {d|│}
 {b|[D]} digest            {d|7d ago} {d|│} • Three merges: the lint fix, the changelog and the CI cache bump.
     {b|●}{d| Which channel?}         {d|│} {d|  hello · 25 Nov 21:03}
                              {d|│}
{b|▌}{b|[H]} {b|hello}             {d|7d ago} {d|│} {d|❯} @digest summarize the open review threads
{b|▌}    {b|●}{d| Ship the release?}      {d|│} {d|  ada → digest · 25 Nov 21:04}
                              {d|│}
 {b|[N]} nightly-report           {d|│} • Two threads wait on you: the release notes and the cache key.
     ✗{d| Run failed 7d ago}      {d|│} {d|  digest · 25 Nov 21:04}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│}
                              {d|│} {b|●} {d|hello asks: }Ship the release?{d| · Alt+2 → inbox}
                              {d|│} {d|────────────────────────────────────────────────────────────────────────────────────────────────── hello ──}
                              {d|│} {d|❯} {d|Enter to type}
                              {d|│} {d|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {d|Activity read 2m ago}
 {d|Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page · Enter type}
 {d|/ commands · ? help · b bot · Ctrl+C exit · Ctrl+D exit}
```

### M58 chat-light-theme

Note: WAITS FOR 020.005: the same chat on a light terminal with the light pair the theme of 005 takes. This unit does not draw it, because the app cannot know the background until then.
Orca: Chat: the transcript scrolls from the top of its pane with the composer pinned under it (src/renderer/src/components/native-chat/NativeChatTranscriptViewport.tsx:59), your own message in a bordered bubble of at most 80 percent, the reply plain (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19). Folded ask: one line above the composer (mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx:19)
Claude: Claude Code: the operator turn is a band behind its own text with the mark before it, the reply is plain text after a mark with a two column hang, one blank line between turns and a muted line of metadata after it (research/claude-code-shapes.md, CC-01 to CC-05)

```frame id=M58 name=chat-light-theme cols=140 rows=40 before=27-chat-rows caret=none light=yes
 {b|bots}   {m|1 Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 }{b|Chat}
{m|──────────────────────────────┬────────────────}{b|━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|hello · 6 messages · conversations/hello.jsonl}
                              {m|│}
 {t| A } archive                  {m|│} {#636363/#dedede|❯ }{#1e1e1e/#dedede|what changed on main since yesterday? }
     {m|Run ended 7d ago}         {m|│} {m|  ada → hello · 25 Nov 21:02}
                              {m|│}
 {t| D } digest            {m|7d ago} {m|│} • Three merges landed on main:
     {q|●}{m| Which channel?}         {m|│}   - the lint fix, which also removes the two unused imports in the status reader
                              {m|│}   - the changelog for the release notes
{b|▌}{t| H } {b|hello}             {m|7d ago} {m|│}   - the CI cache bump
{b|▌}    {q|●}{m| Ship the release?}      {m|│}
                              {m|│}   The cache key is now:
 {t| N } nightly-report           {m|│}
     {f|✗}{m| Run failed 7d ago}      {m|│}     cargo-linux-v2-$CARGO_LOCK_HASH
                              {m|│}
                              {m|│}   The release is ready once the notes are approved.
                              {m|│} {m|  hello · 25 Nov 21:03}
                              {m|│}
                              {m|│} {#636363/#dedede|❯ }{#1e1e1e/#dedede|@digest summarize the open review threads }
                              {m|│} {m|  ada → digest · 25 Nov 21:04}
                              {m|│}
                              {m|│} {f|✗ }failed: environment
                              {m|│} {m|  digest · 25 Nov 21:04}
                              {m|│}
                              {m|│} {#636363/#dedede|❯ }{#1e1e1e/#dedede|@digest try again }
                              {m|│} {m|  ada → digest · 25 Nov 21:05}
                              {m|│}
                              {m|│} • Two threads wait on you: the release notes and the cache key.
                              {m|│} {m|  digest · 25 Nov 21:05}
                              {m|│}
                              {m|│}
                              {m|│}
                              {m|│} {q|● }{m|hello asks: }Ship the release?{m| · Alt+2 → inbox}
                              {m|│} {m|────────────────────────────────────────────────────────────────────────────────────────────────── hello ──}
                              {m|│} {m|❯} {m|Enter to type}
                              {m|│} {m|───────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Activity read 2m ago}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page · Enter type}
 {m|/ commands · ? help · b bot · Ctrl+C exit · Ctrl+D exit}
```
