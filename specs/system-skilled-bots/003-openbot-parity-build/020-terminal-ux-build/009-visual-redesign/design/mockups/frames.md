# Target frames

Each frame below is a target screen of the bots-ui redesign, in the tag syntax this file's build script reads.


The 18 target frames. Tag syntax: `{R|text}` draws text in role R, where R is one of `m` muted, `b` bold, `a` accent, `A` accent bold, `y` attention, `Y` attention bold, `r` error, `g` done and `w` working. The role is the characters between `{` and the first `|`, and the text runs to the next `}`, so a text may hold `|`. Untagged text is the terminal default. A row is padded with spaces to `cols` and a frame to `rows`.

### M01 activity-rows

Note: Activity with rows at 140x40: one top bar with the active tab underlined, group headings with counts, the detail card sized to its fields and the notice on the status row.

```frame id=M01 name=activity-rows cols=140 rows=40 before=05-activity-rows caret=none light=no
 {b|bots}   {m|1}{b| Activity}   {m|2 Inbox}{b| (2)}   {m|3 Routines}   {m|4 Chat}                                                                {m|4 bots · index 6d ago}
{m|────────}{a|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Activity}  {m|7 groups · 10 rows}                                                                {m|╭─}{b| hello }{m|────────────────────────────────────╮}
                                                                                             {m|│} {m|state     }{b|needs you}                        {m|│}
 {b|Needs you}  {m|2}                                                                                {m|│} {m|when      }2026-11-25T21:12:04Z             {m|│}
 {A|❯} {Y|!} {b|hello               }{m|6d ago}                                                              {m|│} {m|actor     }ada                              {m|│}
   {Y|!} digest              {m|6d ago}                                                              {m|│} {m|identity  }skilled-scratch/hello            {m|│}
 {b|Working}  {m|1}                                                                                  {m|│} {m|run       }20261125T211204Z-7c1e9a40        {m|│}
   {w|·} nightly-report      {m|now}                                                                 {m|╰────────────────────────────────────────────╯}
 {b|Scheduled}  {m|2}
   {m|○} digest              {m|6d ago}
   {m|○} nightly-report      {m|6d ago}
 {b|Done}  {m|1}
   {g|✓} hello               {m|6d ago}
 {b|Stopped}  {m|1}
   {m|–} archive             {m|6d ago}
 {b|Failed}  {m|1}
   {r|✗} nightly-report      {m|6d ago}
 {b|Recurring}  {m|2}
   {m|↻} digest              {m|every 6h}
   {m|↻} nightly-report      {m|daily 02:00}
















 {m|1 working · read 0s ago}                                                                              {Y|!}{b| 2 pending approvals}{m| · Alt+2 → inbox}
 Alt+1..4{m| tabs · }[ ]{m| cycle · }↑↓ jk{m| select · }PgUp/PgDn{m| page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

Note: Inbox with rows at 140x40: the question beside the bot, the expired row muted and a card that says what Enter does.

```frame id=M02 name=inbox-rows cols=140 rows=40 before=10-inbox-rows caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2}{b| Inbox}{b| (2)}   {m|3 Routines}   {m|4 Chat}                                                                {m|4 bots · index 6d ago}
{m|─────────────────────}{a|━━━━━━━}{m|────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Inbox}  {m|2 open · 1 expired}                                                                   {m|╭─}{b| hello }{m|────────────────────────────────────╮}
                                                                                             {m|│} {m|question  }Ship the release?                {m|│}
 {A|❯} {Y|!} {b|hello            }{m|6d ago   }Ship the release?                                             {m|│} {m|kind      }decision                         {m|│}
   {Y|!} digest           {m|6d ago   }Which channel?                                                {m|│} {m|state     }{b|open}                             {m|│}
     {m|archive          6d ago   Delete the old runs? · expired}                                {m|│} {m|asked     }2026-11-25T21:12:04Z             {m|│}
                                                                                             {m|│} {m|expires   }2026-11-26T21:12:04Z             {m|│}
   {m|Expired items stay listed and cannot be answered.}                                         {m|│} {m|options   }none                             {m|│}
                                                                                             {m|│} {m|item      }20261125T211204Z-7c1e9a40        {m|│}
                                                                                             {m|│}                                            {m|│}
                                                                                             {m|│} Enter{m| answers it.}                          {m|│}
                                                                                             {m|╰────────────────────────────────────────────╯}

























 Alt+1..4{m| tabs · }[ ]{m| cycle · }↑↓ jk{m| select · }PgUp/PgDn{m| page · }Enter{m| open}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

Note: Inbox detail at 140x40: the selection moved to the choice item so the card shows its options. The before shot has the first item selected.

```frame id=M03 name=inbox-detail cols=140 rows=40 before=59-detail-wide caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2}{b| Inbox}{b| (2)}   {m|3 Routines}   {m|4 Chat}                                                                {m|4 bots · index 6d ago}
{m|─────────────────────}{a|━━━━━━━}{m|────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Inbox}  {m|2 open · 1 expired}                                                                   {m|╭─}{b| digest }{m|───────────────────────────────────╮}
                                                                                             {m|│} {m|question  }Which channel?                   {m|│}
   {Y|!} hello            {m|6d ago   }Ship the release?                                             {m|│} {m|kind      }choice                           {m|│}
 {A|❯} {Y|!} {b|digest           }{m|6d ago   }Which channel?                                                {m|│} {m|state     }{b|open}                             {m|│}
     {m|archive          6d ago   Delete the old runs? · expired}                                {m|│} {m|asked     }2026-11-25T21:05:04Z             {m|│}
                                                                                             {m|│} {m|expires   }2026-11-26T21:05:04Z             {m|│}
   {m|Expired items stay listed and cannot be answered.}                                         {m|│} {m|options   }email, chat                      {m|│}
                                                                                             {m|│} {m|item      }20261125T210504Z-3f9d2b11        {m|│}
                                                                                             {m|│}                                            {m|│}
                                                                                             {m|│} Enter{m| answers it.}                          {m|│}
                                                                                             {m|╰────────────────────────────────────────────╯}

























 Alt+1..4{m| tabs · }[ ]{m| cycle · }↑↓ jk{m| select · }PgUp/PgDn{m| page · }Enter{m| open}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

Note: Routines with rows at 140x40: muted labels, the failed outcome in bold text and the routine card.

```frame id=M04 name=routines-rows cols=140 rows=40 before=15-routines-rows caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox}{b| (2)}   {m|3}{b| Routines}   {m|4 Chat}                                                                {m|4 bots · index 6d ago}
{m|───────────────────────────────────}{a|━━━━━━━━━━}{m|───────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Routines}  {m|2 routines}                                                                        {m|╭─}{b| digest }{m|───────────────────────────────────╮}
                                                                                             {m|│} {m|what      }the morning digest               {m|│}
 {A|❯} {b|digest}                                                                                    {m|│} {m|starts    }every 6h                         {m|│}
     {m|starts  }every 6h{m| · does }tell{m| · until }"the digest is sent"                               {m|│} {m|does      }tell                             {m|│}
     {m|state   enabled · streak 0 · next 2026-12-01T00:15:00Z · last completed}                 {m|│} {m|until     }the digest is sent               {m|│}
                                                                                             {m|│} {m|until met }-                                {m|│}
   {b|nightly-report}                                                                            {m|│} {m|streak    }0                                {m|│}
     {m|starts  }daily 02:00{m| · does }act{m| · until }"the report is filed"                            {m|│} {m|next      }2026-12-01T00:15:00Z             {m|│}
     {m|state   enabled · streak 1 · next 2026-12-01T02:00:00Z · last }{b|failed}                    {m|│} {m|last run  }20261130T181500Z-digest          {m|│}
                                                                                             {m|│}           completed                        {m|│}
                                                                                             {m|│} {m|last fire }2026-11-30T18:15:00Z on-time     {m|│}
                                                                                             {m|│} {m|missed    }0                                {m|│}
                                                                                             {m|│} {m|switch    }enabled                          {m|│}
                                                                                             {m|╰────────────────────────────────────────────╯}





















                                                                                                      {Y|!}{b| 2 pending approvals}{m| · Alt+2 → inbox}
 Alt+1..4{m| tabs · }[ ]{m| cycle · }↑↓ jk{m| select · }PgUp/PgDn{m| page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

Note: Chat with a reply at 140x40: message headers with the name in bold and the composer as a rounded box at rest.

```frame id=M05 name=chat-reply cols=140 rows=40 before=27-chat-rows caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox}{b| (2)}   {m|3 Routines}   {m|4}{b| Chat}                                                                {m|4 bots · index 6d ago}
{m|────────────────────────────────────────────────}{a|━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────}
 {m|Chat}  {m|hello · 4 messages}                                                                    {m|╭─}{b| hello }{m|────────────────────────────────────╮}
                                                                                             {m|│} {m|conversation  }hello                        {m|│}
                                                                                             {m|│} {m|default bot   }hello                        {m|│}
                                                                                             {m|│} {m|messages      }4                            {m|│}
                                                                                             {m|│} {m|last reply    }digest · 21:04               {m|│}
                                                                                             {m|│} {m|run           }20261125T210410Z-c2a81f3e    {m|│}
                                                                                             {m|│} {m|file          }conversations/hello.jsonl    {m|│}
                                                                                             {m|╰────────────────────────────────────────────╯}












   {b|ada}{m| → hello  21:02}
     what changed on main since yesterday?

 {g|✓} {b|hello}{m|  21:03}
     Three merges: the lint fix, the changelog and the CI cache bump.

   {b|ada}{m| → digest  21:04}
     @digest summarize the open review threads

 {g|✓} {b|digest}{m|  21:04}
     Two threads wait on you: the release notes and the cache key.

 {m|╭─ hello ────────────────────────────────────────────────────────────────────────────────╮}
 {m|│} {m|❯} {m|Enter to type}                                                                        {m|│}
 {m|╰────────────────────────────────────────────────────────────────────────────────────────╯}
                                                                                                      {Y|!}{b| 2 pending approvals}{m| · Alt+2 → inbox}
 Alt+1..4{m| tabs · }[ ]{m| cycle · }↑↓{m| scroll · }PgUp/PgDn{m| page · }Enter{m| type}
 {m|/ commands · ? help · b bot · Ctrl+C exit · Ctrl+D exit}
```

Note: Approval overlay at 140x40: a docked card as tall as its content, with the inbox kept in view behind it, muted, across the full width inside the margins.

```frame id=M06 name=overlay-approval cols=140 rows=40 before=40-overlay-approval caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2}{b| Inbox}{b| (2)}   {m|3 Routines}   {m|4 Chat}                                                                {m|4 bots · index 6d ago}
{m|─────────────────────}{a|━━━━━━━}{m|────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Inbox}  {m|2 open · 1 expired}

 {m|❯} {m|!} {m|hello}            {m|6d ago   Ship} {m|the} {m|release?}
   {m|!} {m|digest}           {m|6d ago   Which} {m|channel?}
     {m|archive          6d ago   Delete the old runs? · expired}

   {m|Expired items stay listed and cannot be answered.}

















 {a|╭─}{b| Approval }{a|─────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────╮}
 {a|│} {m|hello · open · 6d ago}                                                                                                                  {a|│}
 {a|│}                                                                                                                                        {a|│}
 {a|│} {b|Ship the release?}                                                                                                                      {a|│}
 {a|│}                                                                                                                                        {a|│}
 {a|│} {m|  1.} Approve once                                                                                                                      {a|│}
 {a|│} {m|  2.} Deny                                                                                                                              {a|│}
 {a|│} {m|  3.} Type an answer…                                                                                                                   {a|│}
 {a|│}                                                                                                                                        {a|│}
 {a|│} {m|status   ready}                                                                                                                         {a|│}
 {a|╰────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────╯}

 ↑↓{m| move · }1-9{m| pick · }t{m| type · }n{m| deny · }y{m| approve once · }Esc{m| close}
 Enter{m| pick · }PgUp/PgDn{m| page · }Ctrl+C{m| close · }Ctrl+D{m| exit}
```

Note: First-run page at 140x40: a card that names the next command to run.

```frame id=M07 name=first-run cols=140 rows=40 before=16-first-run caret=none light=no
 {b|bots}   {m|1}{b| Activity}   {m|2 Inbox}   {m|3 Routines}   {m|4 Chat}                                                                     {m|0 bots · index never}
{m|────────}{a|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|╭─}{b| First run }{m|──────────────────────────────────────────────────────────────╮}
 {m|│} {b|No bot in this repository yet.}                                           {m|│}
 {m|│}                                                                          {m|│}
 {m|│} {g|✓}  bots CLI       {m|answered the status read}                               {m|│}
 {m|│} {m|○}  status index   {m|not built yet}                                          {m|│}
 {m|│} {m|                  run  }{b|bots status --rebuild}                             {m|│}
 {m|│} {m|○}  bot            {m|none installed}                                         {m|│}
 {m|│} {m|                  run  }{b|/bots:create}{m|  to write the first one}              {m|│}
 {m|│}                                                                          {m|│}
 {m|│} {m|The tabs fill in once a bot is installed.}                                {m|│}
 {m|╰──────────────────────────────────────────────────────────────────────────╯}
























 {m|0 working · read 0s ago}
 Alt+1..4{m| tabs · }[ ]{m| cycle · }↑↓ jk{m| select · }PgUp/PgDn{m| page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

Note: Empty Activity at 140x40: the empty state with no detail card and no full-height rule.

```frame id=M08 name=activity-empty cols=140 rows=40 before=04-activity-empty caret=none light=no
 {b|bots}   {m|1}{b| Activity}   {m|2 Inbox}{b| (2)}   {m|3 Routines}   {m|4 Chat}                                                                {m|4 bots · index 6d ago}
{m|────────}{a|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Activity}

   No activity yet.
   {m|A run appears here once a bot has run.}































 {m|0 working · read 0s ago}                                                                              {Y|!}{b| 2 pending approvals}{m| · Alt+2 → inbox}
 Alt+1..4{m| tabs · }[ ]{m| cycle · }↑↓ jk{m| select · }PgUp/PgDn{m| page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

Note: Activity at 100x30: no detail card below 120 columns, everything else as at 140.

```frame id=M09 name=narrow-100 cols=100 rows=30 before=74-narrow caret=none light=no
 {b|bots}   {m|1}{b| Activity}   {m|2 Inbox}{b| (2)}   {m|3 Routines}   {m|4 Chat}                        {m|4 bots · index 6d ago}
{m|────────}{a|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────}
 {m|Activity}  {m|7 groups · 10 rows}

 {b|Needs you}  {m|2}
 {A|❯} {Y|!} {b|hello               }{m|6d ago}
   {Y|!} digest              {m|6d ago}
 {b|Working}  {m|1}
   {w|·} nightly-report      {m|now}
 {b|Scheduled}  {m|2}
   {m|○} digest              {m|6d ago}
   {m|○} nightly-report      {m|6d ago}
 {b|Done}  {m|1}
   {g|✓} hello               {m|6d ago}
 {b|Stopped}  {m|1}
   {m|–} archive             {m|6d ago}
 {b|Failed}  {m|1}
   {r|✗} nightly-report      {m|6d ago}
 {b|Recurring}  {m|2}
   {m|↻} digest              {m|every 6h}
   {m|↻} nightly-report      {m|daily 02:00}






 {m|1 working · read 0s ago}                                      {Y|!}{b| 2 pending approvals}{m| · Alt+2 → inbox}
 Alt+1..4{m| tabs · }[ ]{m| cycle · }↑↓ jk{m| select · }PgUp/PgDn{m| page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

Note: The 24x8 floor: the tab bar collapses to digits and one list row now shows.

```frame id=M10 name=floor-24x8 cols=24 rows=8 before=77-tight-activity caret=none light=no
 {m|1}{b| Activity}  {b|2}  {m|3}  {m|4}
{m|─}{a|━━━━━━━━━━}{m|─────────────}
 {m|Activity}

 {A|❯} {Y|!} {b|hello      }{m|6d ago}
    {Y|!}{b| 2 pending}{m| · Alt+2}
 Alt+1..4{m| tabs}
 {m|? help · Ctrl+D exit}
```

Note: Empty Inbox at 140x40: no count on the tab and no detail column.

```frame id=M11 name=inbox-empty cols=140 rows=40 before=09-inbox-empty caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2}{b| Inbox}   {m|3 Routines}   {m|4 Chat}                                                                    {m|4 bots · index 6d ago}
{m|─────────────────────}{a|━━━━━━━}{m|────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Inbox}

   No open or expired items.
   {m|A bot that needs an answer appears here.}
































 Alt+1..4{m| tabs · }[ ]{m| cycle · }↑↓ jk{m| select · }PgUp/PgDn{m| page · }Enter{m| open}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

Note: Chat while typing at 140x40: the composer border and prompt in the accent, with the caret.

```frame id=M12 name=chat-typing cols=140 rows=40 before=32-chat-typing caret=5,35 light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox}{b| (2)}   {m|3 Routines}   {m|4}{b| Chat}                                                                {m|4 bots · index 6d ago}
{m|────────────────────────────────────────────────}{a|━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────}
 {m|Chat}  {m|hello · 4 messages}                                                                    {m|╭─}{b| hello }{m|────────────────────────────────────╮}
                                                                                             {m|│} {m|conversation  }hello                        {m|│}
                                                                                             {m|│} {m|default bot   }hello                        {m|│}
                                                                                             {m|│} {m|messages      }4                            {m|│}
                                                                                             {m|│} {m|last reply    }digest · 21:04               {m|│}
                                                                                             {m|│} {m|run           }20261125T210410Z-c2a81f3e    {m|│}
                                                                                             {m|│} {m|file          }conversations/hello.jsonl    {m|│}
                                                                                             {m|╰────────────────────────────────────────────╯}












   {b|ada}{m| → hello  21:02}
     what changed on main since yesterday?

 {g|✓} {b|hello}{m|  21:03}
     Three merges: the lint fix, the changelog and the CI cache bump.

   {b|ada}{m| → digest  21:04}
     @digest summarize the open review threads

 {g|✓} {b|digest}{m|  21:04}
     Two threads wait on you: the release notes and the cache key.

 {a|╭─}{m| hello }{a|────────────────────────────────────────────────────────────────────────────────╮}
 {a|│} {a|❯} {m|Enter sends}                                                                          {a|│}
 {a|╰────────────────────────────────────────────────────────────────────────────────────────╯}
                                                                                                      {Y|!}{b| 2 pending approvals}{m| · Alt+2 → inbox}
 {m|type message · }Enter{m| send · }↑↓{m| history · }Bksp{m| delete · }Esc{m| leave · }Ctrl+U{m| clear}
 Ctrl+J{m| new line · }←→ Home End{m| move · }Ctrl+C{m| leave · }Ctrl+D{m| exit}
```

Note: Command menu at 140x40: docked and sized to its one entry.

```frame id=M13 name=command-menu cols=140 rows=40 before=53-palette-filter caret=none light=no
 {b|bots}   {m|1}{b| Activity}   {m|2 Inbox}{b| (2)}   {m|3 Routines}   {m|4 Chat}                                                                {m|4 bots · index 6d ago}
{m|────────}{a|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Activity}  {m|7 groups · 10 rows}                                                                {m|╭─} {m|hello} {m|────────────────────────────────────╮}
                                                                                             {m|│} {m|state     needs} {m|you}                        {m|│}
 {m|Needs} {m|you}  {m|2}                                                                                {m|│} {m|when      2026-11-25T21:12:04Z}             {m|│}
 {m|❯} {m|!} {m|hello}               {m|6d ago}                                                              {m|│} {m|actor     ada}                              {m|│}
   {m|!} {m|digest}              {m|6d ago}                                                              {m|│} {m|identity  skilled-scratch/hello}            {m|│}
 {m|Working}  {m|1}                                                                                  {m|│} {m|run       20261125T211204Z-7c1e9a40}        {m|│}
   {m|·} {m|nightly-report}      {m|now}                                                                 {m|╰────────────────────────────────────────────╯}
 {m|Scheduled}  {m|2}
   {m|○} {m|digest}              {m|6d ago}
   {m|○} {m|nightly-report}      {m|6d ago}
 {m|Done}  {m|1}
   {m|✓} {m|hello}               {m|6d ago}
 {m|Stopped}  {m|1}
   {m|–} {m|archive}             {m|6d ago}
 {m|Failed}  {m|1}
   {m|✗} {m|nightly-report}      {m|6d ago}
 {m|Recurring}  {m|2}
   {m|↻} {m|digest}              {m|every 6h}
   {m|↻} {m|nightly-report}      {m|daily 02:00}











 {a|╭─}{b| Commands }{a|────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}{m| 1 of 1 }{a|─╮}
 {a|│} /run                                                                                                                                   {a|│}
 {a|│}                                                                                                                                        {a|│}
 {a|│} {A|❯}{b| run      }{m|bots run -- hello}                                                                                                           {a|│}
 {a|╰────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────╯}
 {m|1 working · read 0s ago}
 ↑↓{m| select · }{m|type to filter · }Bksp{m| delete · }Enter{m| select · }Esc{m| close}
 Ctrl+C{m| close · }Ctrl+D{m| exit}
```

Note: NO_COLOR at 140x40: every meaning still reads by glyph and weight.

```frame id=M14 name=no-color cols=140 rows=40 before=81-no-color caret=none light=no
 {b|bots}   {m|1}{b| Activity}   {m|2 Inbox}{b| (2)}   {m|3 Routines}   {m|4 Chat}                                                                {m|4 bots · index 6d ago}
{m|────────}━━━━━━━━━━{m|──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Activity}  {m|7 groups · 10 rows}                                                                {m|╭─}{b| hello }{m|────────────────────────────────────╮}
                                                                                             {m|│} {m|state     }{b|needs you}                        {m|│}
 {b|Needs you}  {m|2}                                                                                {m|│} {m|when      }2026-11-25T21:12:04Z             {m|│}
 {b|❯} {b|!} {b|hello               }{m|6d ago}                                                              {m|│} {m|actor     }ada                              {m|│}
   {b|!} digest              {m|6d ago}                                                              {m|│} {m|identity  }skilled-scratch/hello            {m|│}
 {b|Working}  {m|1}                                                                                  {m|│} {m|run       }20261125T211204Z-7c1e9a40        {m|│}
   · nightly-report      {m|now}                                                                 {m|╰────────────────────────────────────────────╯}
 {b|Scheduled}  {m|2}
   {m|○} digest              {m|6d ago}
   {m|○} nightly-report      {m|6d ago}
 {b|Done}  {m|1}
   ✓ hello               {m|6d ago}
 {b|Stopped}  {m|1}
   {m|–} archive             {m|6d ago}
 {b|Failed}  {m|1}
   ✗ nightly-report      {m|6d ago}
 {b|Recurring}  {m|2}
   {m|↻} digest              {m|every 6h}
   {m|↻} nightly-report      {m|daily 02:00}
















 {m|1 working · read 0s ago}                                                                              {b|! 2 pending approvals}{m| · Alt+2 → inbox}
 Alt+1..4{m| tabs · }[ ]{m| cycle · }↑↓ jk{m| select · }PgUp/PgDn{m| page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

Note: The --ascii frame at 140x40: a stand-in for every glyph.

```frame id=M15 name=ascii cols=140 rows=40 before=83-ascii-activity caret=none light=no
 {b|bots}   {m|1}{b| Activity}   {m|2 Inbox}{b| (2)}   {m|3 Routines}   {m|4 Chat}                                                                {m|4 bots - index 6d ago}
{m|--------}{a|==========}{m|--------------------------------------------------------------------------------------------------------------------------}
 {m|Activity}  {m|7 groups - 10 rows}                                                                {m|+-}{b| hello }{m|------------------------------------+}
                                                                                             {m||} {m|state     }{b|needs you}                        {m||}
 {b|Needs you}  {m|2}                                                                                {m||} {m|when      }2026-11-25T21:12:04Z             {m||}
 {A|>} {Y|!} {b|hello               }{m|6d ago}                                                              {m||} {m|actor     }ada                              {m||}
   {Y|!} digest              {m|6d ago}                                                              {m||} {m|identity  }skilled-scratch/hello            {m||}
 {b|Working}  {m|1}                                                                                  {m||} {m|run       }20261125T211204Z-7c1e9a40        {m||}
   {w|*} nightly-report      {m|now}                                                                 {m|+--------------------------------------------+}
 {b|Scheduled}  {m|2}
   {m|o} digest              {m|6d ago}
   {m|o} nightly-report      {m|6d ago}
 {b|Done}  {m|1}
   {g|+} hello               {m|6d ago}
 {b|Stopped}  {m|1}
   {m|-} archive             {m|6d ago}
 {b|Failed}  {m|1}
   {r|x} nightly-report      {m|6d ago}
 {b|Recurring}  {m|2}
   {m|r} digest              {m|every 6h}
   {m|r} nightly-report      {m|daily 02:00}
















 {m|1 working - read 0s ago}                                                                              {Y|!}{b| 2 pending approvals}{m| - Alt+2 > inbox}
 Alt+1..4{m| tabs - }[ ]{m| cycle - }^v jk{m| select - }PgUp/PgDn{m| page}
 {m|/ commands - ? help - Ctrl+C exit - Ctrl+D exit}
```

Note: Chat at the 24x8 floor: the caption, the newest line and the bare composer row.

```frame id=M16 name=floor-24x8-chat cols=24 rows=8 before=80-tight-chat caret=none light=no
 {m|1}  {b|2}  {m|3}  {m|4}{b| Chat}
{m|──────────}{a|━━━━━━}{m|────────}
 {m|Chat}  {m|hello}
   Two threads wait on…
 {m|❯} {m|Enter to type}
    {Y|!}{b| 2 pending}{m| · Alt+2}
 Alt+1..4{m| tabs}
 {m|? help · Ctrl+D exit}
```

Note: Help panel at 140x40: sized to its rows, with keys in text and verbs muted.

```frame id=M17 name=help-panel cols=140 rows=40 before=56-help-panel caret=none light=no
 {b|bots}   {m|1}{b| Activity}   {m|2 Inbox}{b| (2)}   {m|3 Routines}   {m|4 Chat}                                                                {m|4 bots · index 6d ago}
{m|────────}{a|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Activity}  {m|7 groups · 10 rows}                                                                {m|╭─} {m|hello} {m|────────────────────────────────────╮}
                                                                                             {m|│} {m|state     needs} {m|you}                        {m|│}
 {m|Needs} {m|you}  {m|2}                                                                                {m|│} {m|when      2026-11-25T21:12:04Z}             {m|│}
 {m|❯} {m|!} {m|hello}               {m|6d ago}                                                              {m|│} {m|actor     ada}                              {m|│}
   {m|!} {m|digest}              {m|6d ago}                                                              {m|│} {m|identity  skilled-scratch/hello}            {m|│}
 {m|Working}  {m|1}                                                                                  {m|│} {m|run       20261125T211204Z-7c1e9a40}        {m|│}
   {m|·} {m|nightly-report}      {m|now}                                                                 {m|╰────────────────────────────────────────────╯}
 {m|Scheduled}  {m|2}
   {m|○} {m|digest}              {m|6d ago}
   {m|○} {m|nightly-report}      {m|6d ago}
 {m|Done}  {m|1}
   {m|✓} {m|hello}               {m|6d ago}
 {m|Stopped}  {m|1}
   {m|–} {m|archive}             {m|6d ago}
 {m|Failed}  {m|1}
   {m|✗} {m|nightly-report}      {m|6d ago}
 {m|Recurring}  {m|2}
   {m|↻} {m|digest}              {m|every 6h}
   {m|↻} {m|nightly-report}      {m|daily 02:00}



 {a|╭─}{b| Keys }{a|─────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────╮}
 {a|│} {b|Activity tab}                                                                                                                           {a|│}
 {a|│}   Alt+1..4{m| tabs}           [ ]{m| cycle}               ↑↓ jk{m| select}                                                                         {a|│}
 {a|│}   PgUp/PgDn{m| page}          /{m| commands}              ?{m| help}                                                                               {a|│}
 {a|│}   Ctrl+C{m| exit}             Ctrl+D{m| exit}             Ctrl+P{m| commands}                                                                      {a|│}
 {a|│}   r{m| refresh}               Ctrl+L{m| redraw}           Ctrl+Z{m| suspend}                                                                       {a|│}
 {a|│}   Enter{m| open}                                                                                                                           {a|│}
 {a|│}                                                                                                                                        {a|│}
 {a|│} {b|Command menu}                                                                                                                           {a|│}
 {a|│}   ↑↓{m| select}               {m|type to filter}          Bksp{m| delete}                                                                          {a|│}
 {a|│}   Enter{m| select}            Esc{m| close}               Enter{m| confirm}                                                                        {a|│}
 {a|│}   Esc{m| back}                Ctrl+C{m| close}            y{m| run}                                                                                {a|│}
 {a|╰────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────╯}
 {m|1 working · read 0s ago}
 ↑↓{m| scroll · }PgUp/PgDn{m| page · }Esc/?{m| close}
 Ctrl+C{m| close · }Ctrl+D{m| exit}
```

Note: M01 on a light terminal with the default 16 colours, the worst case. The before shot is the dark one.

```frame id=M18 name=light-terminal cols=140 rows=40 before=05-activity-rows caret=none light=yes
 {b|bots}   {m|1}{b| Activity}   {m|2 Inbox}{b| (2)}   {m|3 Routines}   {m|4 Chat}                                                                {m|4 bots · index 6d ago}
{m|────────}{a|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Activity}  {m|7 groups · 10 rows}                                                                {m|╭─}{b| hello }{m|────────────────────────────────────╮}
                                                                                             {m|│} {m|state     }{b|needs you}                        {m|│}
 {b|Needs you}  {m|2}                                                                                {m|│} {m|when      }2026-11-25T21:12:04Z             {m|│}
 {A|❯} {Y|!} {b|hello               }{m|6d ago}                                                              {m|│} {m|actor     }ada                              {m|│}
   {Y|!} digest              {m|6d ago}                                                              {m|│} {m|identity  }skilled-scratch/hello            {m|│}
 {b|Working}  {m|1}                                                                                  {m|│} {m|run       }20261125T211204Z-7c1e9a40        {m|│}
   {w|·} nightly-report      {m|now}                                                                 {m|╰────────────────────────────────────────────╯}
 {b|Scheduled}  {m|2}
   {m|○} digest              {m|6d ago}
   {m|○} nightly-report      {m|6d ago}
 {b|Done}  {m|1}
   {g|✓} hello               {m|6d ago}
 {b|Stopped}  {m|1}
   {m|–} archive             {m|6d ago}
 {b|Failed}  {m|1}
   {r|✗} nightly-report      {m|6d ago}
 {b|Recurring}  {m|2}
   {m|↻} digest              {m|every 6h}
   {m|↻} nightly-report      {m|daily 02:00}
















 {m|1 working · read 0s ago}                                                                              {Y|!}{b| 2 pending approvals}{m| · Alt+2 → inbox}
 Alt+1..4{m| tabs · }[ ]{m| cycle · }↑↓ jk{m| select · }PgUp/PgDn{m| page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

Note: Chat while typing at 80x24, the tightest size of the approved key lines: the footer has a left margin only, so the 79-column typing line fits whole. The before set has no 80x24 shot.

```frame id=M19 name=chat-typing-80x24 cols=80 rows=24 before=none caret=5,19 light=no
 {b|bots}   {m|1 Activity}   {m|2 Inbox}{b| (2)}   {m|3 Routines}   {m|4}{b| Chat}    {m|4 bots · index 6d ago}
{m|────────────────────────────────────────────────}{a|━━━━━━}{m|──────────────────────────}
 {m|Chat}  {m|hello · 4 messages}



   {b|ada}{m| → hello  21:02}
     what changed on main since yesterday?

 {g|✓} {b|hello}{m|  21:03}
     Three merges: the lint fix, the changelog and the CI cache bump.

   {b|ada}{m| → digest  21:04}
     @digest summarize the open review threads

 {g|✓} {b|digest}{m|  21:04}
     Two threads wait on you: the release notes and the cache key.

 {a|╭─}{m| hello }{a|────────────────────────────────────────────────────────────────────╮}
 {a|│} {a|❯} {m|Enter sends}                                                              {a|│}
 {a|╰────────────────────────────────────────────────────────────────────────────╯}
                                          {Y|!}{b| 2 pending approvals}{m| · Alt+2 → inbox}
 {m|type message · }Enter{m| send · }↑↓{m| history · }Bksp{m| delete · }Esc{m| leave · }Ctrl+U{m| clear}
 Ctrl+J{m| new line · }←→ Home End{m| move · }Ctrl+C{m| leave · }Ctrl+D{m| exit}
```

Note: The failure line takes the whole status row: the red mark, then the words in bold text. The failed status read also shows as a bold flag in the top bar.

```frame id=M20 name=failure-line cols=140 rows=40 before=62-status-failure-line caret=none light=no
 {b|bots}   {m|1}{b| Activity}   {m|2 Inbox}   {m|3 Routines}   {m|4 Chat}                                                                            {b|status failed}
{m|────────}{a|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Activity}

   Loading…  {m|bots activity --json}
































 {r|✗}{b| bots: status --json exited 1: index locked}
 Alt+1..4{m| tabs · }[ ]{m| cycle · }↑↓ jk{m| select · }PgUp/PgDn{m| page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

Note: The warning flag replaces the index info on the right of the top bar, in bold text.

```frame id=M21 name=warning-flag cols=140 rows=40 before=20-header-listener-down caret=none light=no
 {b|bots}   {m|1}{b| Activity}   {m|2 Inbox}{b| (2)}   {m|3 Routines}   {m|4 Chat}                                                              {b|listener down: telegram}
{m|────────}{a|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Activity}  {m|7 groups · 10 rows}                                                                {m|╭─}{b| hello }{m|────────────────────────────────────╮}
                                                                                             {m|│} {m|state     }{b|needs you}                        {m|│}
 {b|Needs you}  {m|2}                                                                                {m|│} {m|when      }2026-11-25T21:12:04Z             {m|│}
 {A|❯} {Y|!} {b|hello               }{m|6d ago}                                                              {m|│} {m|actor     }ada                              {m|│}
   {Y|!} digest              {m|6d ago}                                                              {m|│} {m|identity  }skilled-scratch/hello            {m|│}
 {b|Working}  {m|1}                                                                                  {m|│} {m|run       }20261125T211204Z-7c1e9a40        {m|│}
   {w|·} nightly-report      {m|now}                                                                 {m|╰────────────────────────────────────────────╯}
 {b|Scheduled}  {m|2}
   {m|○} digest              {m|6d ago}
   {m|○} nightly-report      {m|6d ago}
 {b|Done}  {m|1}
   {g|✓} hello               {m|6d ago}
 {b|Stopped}  {m|1}
   {m|–} archive             {m|6d ago}
 {b|Failed}  {m|1}
   {r|✗} nightly-report      {m|6d ago}
 {b|Recurring}  {m|2}
   {m|↻} digest              {m|every 6h}
   {m|↻} nightly-report      {m|daily 02:00}
















 {m|1 working · read 0s ago}                                                                              {Y|!}{b| 2 pending approvals}{m| · Alt+2 → inbox}
 Alt+1..4{m| tabs · }[ ]{m| cycle · }↑↓ jk{m| select · }PgUp/PgDn{m| page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

Note: Stale with the rows kept: the caption says stale in bold text, and the failure line takes the status row. The Inbox count on its tab keeps the open items in view.

```frame id=M22 name=stale cols=140 rows=40 before=03-activity-stale caret=none light=no
 {b|bots}   {m|1}{b| Activity}   {m|2 Inbox}{b| (2)}   {m|3 Routines}   {m|4 Chat}                                                                {m|4 bots · index 6d ago}
{m|────────}{a|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Activity}{b| · stale 0s}                                                                         {m|╭─}{b| hello }{m|────────────────────────────────────╮}
                                                                                             {m|│} {m|state     }{b|needs you}                        {m|│}
 {b|Needs you}  {m|2}                                                                                {m|│} {m|when      }2026-11-25T21:12:04Z             {m|│}
 {A|❯} {Y|!} {b|hello               }{m|6d ago}                                                              {m|│} {m|actor     }ada                              {m|│}
   {Y|!} digest              {m|6d ago}                                                              {m|│} {m|identity  }skilled-scratch/hello            {m|│}
 {b|Working}  {m|1}                                                                                  {m|│} {m|run       }20261125T211204Z-7c1e9a40        {m|│}
   {w|·} nightly-report      {m|now}                                                                 {m|╰────────────────────────────────────────────╯}
 {b|Scheduled}  {m|2}
   {m|○} digest              {m|6d ago}
   {m|○} nightly-report      {m|6d ago}
 {b|Done}  {m|1}
   {g|✓} hello               {m|6d ago}
 {b|Stopped}  {m|1}
   {m|–} archive             {m|6d ago}
 {b|Failed}  {m|1}
   {r|✗} nightly-report      {m|6d ago}
 {b|Recurring}  {m|2}
   {m|↻} digest              {m|every 6h}
   {m|↻} nightly-report      {m|daily 02:00}
















 {r|✗}{b| bots: activity --json exited 1: index locked}
 Alt+1..4{m| tabs · }[ ]{m| cycle · }↑↓ jk{m| select · }PgUp/PgDn{m| page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

Note: Loading: the caption, one line of text with its command muted and no card.

```frame id=M23 name=loading cols=140 rows=40 before=01-activity-loading caret=none light=no
 {b|bots}   {m|1}{b| Activity}   {m|2 Inbox}{b| (2)}   {m|3 Routines}   {m|4 Chat}                                                                {m|4 bots · index 6d ago}
{m|────────}{a|━━━━━━━━━━}{m|──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Activity}

   Loading…  {m|bots activity --json}
































                                                                                                      {Y|!}{b| 2 pending approvals}{m| · Alt+2 → inbox}
 Alt+1..4{m| tabs · }[ ]{m| cycle · }↑↓ jk{m| select · }PgUp/PgDn{m| page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

Note: A question with its first option selected: the accent mark and the bold option. The before shot has no option selected yet.

```frame id=M24 name=overlay-selected cols=140 rows=40 before=41-overlay-question caret=none light=no
 {b|bots}   {m|1 Activity}   {m|2}{b| Inbox}{b| (2)}   {m|3 Routines}   {m|4 Chat}                                                                {m|4 bots · index 6d ago}
{m|─────────────────────}{a|━━━━━━━}{m|────────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Inbox}  {m|2 open · 1 expired}

 {m| } {m|!} {m|hello}            {m|6d ago   Ship} {m|the} {m|release?}
 {m|❯} {m|!} {m|digest}           {m|6d ago   Which} {m|channel?}
     {m|archive          6d ago   Delete the old runs? · expired}

   {m|Expired items stay listed and cannot be answered.}
















 {a|╭─}{b| Question }{a|─────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────╮}
 {a|│} {m|digest · open · 6d ago}                                                                                                                 {a|│}
 {a|│}                                                                                                                                        {a|│}
 {a|│} {b|Which channel?}                                                                                                                         {a|│}
 {a|│}                                                                                                                                        {a|│}
 {a|│} {A|❯}{m| 1.}{b| email}                                                                                                                             {a|│}
 {a|│} {m|  2.} chat                                                                                                                              {a|│}
 {a|│} {m|  3.} Deny                                                                                                                              {a|│}
 {a|│} {m|  4.} Type an answer…                                                                                                                   {a|│}
 {a|│}                                                                                                                                        {a|│}
 {a|│} {m|status   ready}                                                                                                                         {a|│}
 {a|╰────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────╯}

 ↑↓{m| move · }1-9{m| pick · }t{m| type · }n{m| deny · }Esc{m| close}
 Enter{m| pick · }PgUp/PgDn{m| page · }Ctrl+C{m| close · }Ctrl+D{m| exit}
```
