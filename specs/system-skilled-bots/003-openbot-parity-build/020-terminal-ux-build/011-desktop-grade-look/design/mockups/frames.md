# Desktop-look target frames

Each frame is a body of 009's built design with the surfaces of `../visual-spec.md` laid over it. A `Fills:` line names the rectangles, as `<surface> x,y,w,h` in cells, that take the chrome, raised or selection pair, and `page` cuts a rectangle back to the page. A later rectangle wins. Inside a surface every span takes the pair's own ink, as the surface-scoped look does in the app. A `{#fg/#bg|...}` span is a drawn pair of its own: the turn band or a state chip. `build.py` turns each frame into `.ans`, `.txt` and `.png`, and `build.py --check` compares them with the files on disk.

### D01 activity-120x40

Note: Activity at 120x40 on a dark terminal: the top bar on the chrome pair with the active tab cut back to the page, the selected row and its second line on the selection band, the detail column raised with its open ask on the chrome pair one column in from each edge and no border, so the ask and the band never touch, and a state chip on each needs-you and failed glyph. Base: 009 frame M35.
Fills: chrome 0,0,120,1; page 7,0,12,1; raised 62,2,58,35; chrome 63,4,56,2; selection 0,5,62,2

```frame id=D01 name=activity-120x40 cols=120 rows=40 caret=none page=dark surfaces=dark
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}                                                           {m|4 bots}
{m|───────}{b|━━━━━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|2 need you · 1 working · 1 failed}                             {t| H } {b|hello}  {q|● }{m|1 needs you}

 {m|Needs you 2}                                                   Ship the release?
 {b|❯} {#000000/#ea580c|●} {b|hello}                                            {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
     {m|Ship the release?}
   {#000000/#ea580c|●} digest                                           {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {m|Which channel?}                                            {m|by ada}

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
   {#ffffff/#e40014|✗} nightly-report                                   {m|7d ago}

 {m|Recurring 2}
   {m|↻} digest                                         {m|every 6h}
   {m|↻} nightly-report                              {m|daily 02:00}








 {m|1 working · read 0s ago}                                                                   {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### D02 activity-120x40-light

Note: The same frame on a light terminal that answered the background query: every surface takes its light pair. Base: 009 frame M35.
Fills: chrome 0,0,120,1; page 7,0,12,1; raised 62,2,58,35; chrome 63,4,56,2; selection 0,5,62,2

```frame id=D02 name=activity-120x40-light cols=120 rows=40 caret=none page=light surfaces=light
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}                                                           {m|4 bots}
{m|───────}{b|━━━━━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|2 need you · 1 working · 1 failed}                             {t| H } {b|hello}  {q|● }{m|1 needs you}

 {m|Needs you 2}                                                   Ship the release?
 {b|❯} {#000000/#ea580c|●} {b|hello}                                            {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
     {m|Ship the release?}
   {#000000/#ea580c|●} digest                                           {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {m|Which channel?}                                            {m|by ada}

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
   {#ffffff/#e40014|✗} nightly-report                                   {m|7d ago}

 {m|Recurring 2}
   {m|↻} digest                                         {m|every 6h}
   {m|↻} nightly-report                              {m|daily 02:00}








 {m|1 working · read 0s ago}                                                                   {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### D03 activity-120x40-no-reply

Note: The same frame on a light terminal that did not answer inside the timeout: the dark pairs of the fallback, readable and loud, with every role on a fill drawn in the pair's own text colour. Base: 009 frame M35.
Fills: chrome 0,0,120,1; page 7,0,12,1; raised 62,2,58,35; chrome 63,4,56,2; selection 0,5,62,2

```frame id=D03 name=activity-120x40-no-reply cols=120 rows=40 caret=none page=light surfaces=dark
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}                                                           {m|4 bots}
{m|───────}{b|━━━━━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|2 need you · 1 working · 1 failed}                             {t| H } {b|hello}  {q|● }{m|1 needs you}

 {m|Needs you 2}                                                   Ship the release?
 {b|❯} {#000000/#ea580c|●} {b|hello}                                            {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
     {m|Ship the release?}
   {#000000/#ea580c|●} digest                                           {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {m|Which channel?}                                            {m|by ada}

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
   {#ffffff/#e40014|✗} nightly-report                                   {m|7d ago}

 {m|Recurring 2}
   {m|↻} digest                                         {m|every 6h}
   {m|↻} nightly-report                              {m|daily 02:00}








 {m|1 working · read 0s ago}                                                                   {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### D04 chat-80x24

Note: Chat while typing at 80x24: the top bar on the chrome pair with the Chat tab cut out, each exchange (an operator turn and the reply that answers it) a raised block with the blank row between blocks left on the page, and the composer a raised input editor from its top rule to its bottom rule, its `❯` and its hint kept. The operator turn keeps its own band inside the block. 009's M19 is the same frame without the blocks and the editor. Base: 009 frame M19.
Fills: chrome 0,0,80,1; page 47,0,8,1; raised 0,6,80,5; raised 0,12,80,5; raised 0,18,80,3

```frame id=D04 name=chat-80x24 cols=80 rows=24 caret=3,19 page=dark surfaces=dark
 {b|bots}   {m|1 Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 }{b|Chat}                   {m|4 bots}
{m|───────────────────────────────────────────────}{b|━━━━━━━━}{m|─────────────────────────}
 {m|hello · 4 messages}



 {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|what changed on main since yesterday? }
 {m|  ada → hello · 7d ago}

 • Three merges: the lint fix, the changelog and the CI cache bump.
 {m|  hello · 7d ago}

 {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|@digest summarize the open review threads }
 {m|  ada → digest · 7d ago}

 • Two threads wait on you: the release notes and the cache key.
 {m|  digest · 7d ago}

 {m|───────────────────────────────────────────────────────────────────── hello ──}
 {b|❯}   {m|Enter sends}
 {m|──────────────────────────────────────────────────────────────────────────────}
 {m|Activity read 2m ago}                              {q|● }2 need you{m| · Alt+2 → inbox}
 {m|type message · Enter send · ↑↓ history · Bksp delete · Esc leave · Ctrl+U clear}
 {m|Ctrl+J new line · ←→ Home End move · Ctrl+C leave · Ctrl+D exit}
```

### D05 approval-140x40

Note: Approval at 140x40: the docked panel raised under its accent rule, from its title to the row above the status row, with no border. The body behind it stands on the page, the sidebar's shown bot keeps its selection band, and the inbox row draws no band because its selection mark is gone while the panel holds the keys. Base: 009 frame M06.
Fills: chrome 0,0,140,1; page 20,0,13,1; selection 0,9,30,2; raised 31,29,109,8

```frame id=D05 name=approval-140x40 cols=140 rows=40 caret=none page=dark surfaces=dark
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

### D06 phone-activity-46x36

Note: Phone portrait at 46x36: the top bar on the chrome pair, the selection band across the full width, chips on the needs-you and failed glyphs and the docked detail raised under its rule. Base: 009 frame M37.
Fills: chrome 0,0,46,1; page 0,0,12,1; selection 0,5,46,2; raised 0,28,46,5

```frame id=D06 name=phone-activity-46x36 cols=46 rows=36 caret=none page=dark surfaces=dark
 {m|1 }{b|Activity}  {b|2}  {m|3}  {m|4}                   {m|4 bots}
{b|━━━━━━━━━━━━}{m|──────────────────────────────────}
 {m|2 need you · 1 working · 1 failed}

 {m|Needs you 2}
 {b|❯} {#000000/#ea580c|●} {b|hello}                             {m|7d ago}
     {m|Ship the release?}
   {#000000/#ea580c|●} digest                            {m|7d ago}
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
   {#ffffff/#e40014|✗} nightly-report                    {m|7d ago}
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

### D07 phone-approval-46x36

Note: Phone portrait at 46x36: the approval panel raised at the bottom, where the phone's keys go, with every reply on its own row. Base: 009 frame M41.
Fills: chrome 0,0,46,1; page 3,0,13,1; raised 0,25,46,8

```frame id=D07 name=phone-approval-46x36 cols=46 rows=36 caret=none page=dark surfaces=dark
 {m|1}  {m|2 }{b|Inbox (2)}  {m|3}  {m|4}                  {m|4 bots}
{m|───}{b|━━━━━━━━━━━━━}{m|──────────────────────────────}
 {m|2 need you · 1 expired}

 {m|Permission needed 1}
   {#000000/#ea580c|●} {b|Ship the release?}                 {m|7d ago}
     {m|hello}

 {m|Waiting for you 1}
   {#000000/#ea580c|●} Which channel?                    {m|7d ago}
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

### D08 phone-wide-activity-92x12

Note: Phone landscape at 92x12: the top bar and the selection band cost no row, so the seven body rows of today stay. Base: 009 frame M43.
Fills: chrome 0,0,92,1; page 7,0,12,1; selection 0,4,92,2

```frame id=D08 name=phone-wide-activity-92x12 cols=92 rows=12 caret=none page=dark surfaces=dark
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}                               {m|4 bots}
{m|───────}{b|━━━━━━━━━━━━}{m|─────────────────────────────────────────────────────────────────────────}
 {m|2 need you · 1 working · 1 failed}
 {m|Needs you 2}
 {b|❯} {#000000/#ea580c|●} {b|hello}                                                                           {m|7d ago}
     {m|Ship the release?}
   {#000000/#ea580c|●} digest                                                                          {m|7d ago}
     {m|Which channel?}

 {m|1 working · read 0s ago}                                       {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page}
 {m|/ commands · ? help · Ctrl+C exit · Ctrl+D exit}
```

### D09 phone-wide-chat-92x12

Note: Phone landscape chat at 92x12: the top bar on the chrome pair, the newest exchange a raised block and the one bare composer row a raised input editor. Nothing costs a row or a column. 009's M46 is the same frame without the block and the editor. Base: 009 frame M46.
Fills: chrome 0,0,92,1; page 47,0,8,1; raised 0,2,92,5; raised 0,8,92,1

```frame id=D09 name=phone-wide-chat-92x12 cols=92 rows=12 caret=none page=dark surfaces=dark
 {b|bots}   {m|1 Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 }{b|Chat}                               {m|4 bots}
{m|───────────────────────────────────────────────}{b|━━━━━━━━}{m|─────────────────────────────────────}
 {#a8a8a8/#3a3a3a|❯ }{#e6e6e6/#3a3a3a|@digest summarize the open review threads }
 {m|  ada → digest · 7d ago}

 • Two threads wait on you: the release notes and the cache key.
 {m|  digest · 7d ago}

 {m|❯} {m|Enter to type}
 {m|Activity read 2m ago}                                          {q|● }2 need you{m| · Alt+2 → inbox}
 {m|Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page · Enter type}
 {m|/ commands · ? help · b bot · Ctrl+C exit · Ctrl+D exit}
```

### D10 mono-140x40

Note: Activity at 140x40 under NO_COLOR: no surface, no chip and no band, so the frame is today's mono frame cell for cell. Base: 009 frame M14.

```frame id=D10 name=mono-140x40 cols=140 rows=40 caret=none page=dark surfaces=none
 {b|bots}   {d|1 }{b|Activity}   {d|2 Inbox} (2)   {d|3 Routines}   {d|4 Chat}
{d|───────}{b|━━━━━━━━━━━━}{d|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {d|Bots 4}                       {d|│} {d|2 need you · 1 working · 1 failed}                  {b|[H]} {b|hello}  {b|● }{d|1 needs you}
                              {d|│}
 {b|[A]} archive                  {d|│} {d|Needs you 2}                                        Ship the release?
     {d|Run ended 7d ago}         {d|│} {b|❯} {b|●} {b|hello}                                 {d|7d ago}   {d|Wants your approval · Alt+2 → inbox}
                              {d|│}     {d|Ship the release?}
 {b|[D]} digest            {d|7d ago} {d|│}   {b|●} digest                                {d|7d ago}   {d|asked 7d ago · 25 Nov 21:12}
     {b|●}{d| Which channel?}         {d|│}     {d|Which channel?}                                 {d|by ada}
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

### D11 ascii-140x40

Note: Activity at 140x40 under --ascii on a truecolor terminal: --ascii follows the turn band's rule and draws no surface, so the frame is today's ASCII frame cell for cell. Base: 009 frame M15.

```frame id=D11 name=ascii-140x40 cols=140 rows=40 caret=none page=dark surfaces=none
 {b|bots}   {d|1 }{b|Activity}   {d|2 Inbox} (2)   {d|3 Routines}   {d|4 Chat}
{d|-------}{b|============}{d|-----------+-------------------------------------------------------------------------------------------------------------}
 {d|Bots 4}                       {d||} {d|2 need you - 1 working - 1 failed}                  {b|[H]} {b|hello}  {b|! }{d|1 needs you}
                              {d||}
 {b|[A]} archive                  {d||} {d|Needs you 2}                                        Ship the release?
     {d|Run ended 7d ago}         {d||} {b|>} {b|!} {b|hello}                                 {d|7d ago}   {d|Wants your approval - Alt+2 > inbox}
                              {d||}     {d|Ship the release?}
 {b|[D]} digest            {d|7d ago} {d||}   {b|!} digest                                {d|7d ago}   {d|asked 7d ago - 25 Nov 21:12}
     {b|!}{d| Which channel?}         {d||}     {d|Which channel?}                                 {d|by ada}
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

### D12 colour-16-140x40

Note: Activity at 140x40 at the 16-colour tier: every surface ink is the terminal's own there, so no fill draws and the frame is today's 16-colour frame. Base: 009 frame M36.

```frame id=D12 name=colour-16-140x40 cols=140 rows=40 caret=none page=dark surfaces=none
 {b|bots}   {d|1 }{b|Activity}   {d|2 Inbox} (2)   {d|3 Routines}   {d|4 Chat}
{d|───────}{b|━━━━━━━━━━━━}{d|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {d|Bots 4}                       {d|│} {d|2 need you · 1 working · 1 failed}                  {b|[H]} {b|hello}  {Y|● }{d|1 needs you}
                              {d|│}
 {b|[A]} archive                  {d|│} {d|Needs you 2}                                        Ship the release?
     {d|Run ended 7d ago}         {d|│} {b|❯} {Y|●} {b|hello}                                 {d|7d ago}   {d|Wants your approval · Alt+2 → inbox}
                              {d|│}     {d|Ship the release?}
 {b|[D]} digest            {d|7d ago} {d|│}   {Y|●} digest                                {d|7d ago}   {d|asked 7d ago · 25 Nov 21:12}
     {Y|●}{d| Which channel?}         {d|│}     {d|Which channel?}                                 {d|by ada}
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

### D13 activity-140x40

Note: Activity at 140x40, the operator's desktop window: the top bar on the chrome pair with the Activity tab cut out, the sidebar's shown bot and the list's selected row each on the selection band, the detail column raised beside the list with its open ask on the chrome pair one column in from each edge, and a chip on each needs-you and failed glyph of the list. Base: 009 frame M01.
Fills: chrome 0,0,140,1; page 7,0,12,1; selection 0,10,30,2; selection 31,5,51,2; raised 82,2,58,35; chrome 83,4,56,2

```frame id=D13 name=activity-140x40 cols=140 rows=40 caret=none page=dark surfaces=dark
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}
{m|───────}{b|━━━━━━━━━━━━}{m|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 need you · 1 working · 1 failed}                  {t| H } {b|hello}  {q|● }{m|1 needs you}
                              {m|│}
 {t| A } archive                  {m|│} {m|Needs you 2}                                        Ship the release?
     {m|Run ended 7d ago}         {m|│} {b|❯} {#000000/#ea580c|●} {b|hello}                                 {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
                              {m|│}     {m|Ship the release?}
 {t| D } digest            {m|7d ago} {m|│}   {#000000/#ea580c|●} digest                                {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {q|●}{m| Which channel?}         {m|│}     {m|Which channel?}                                 {m|by ada}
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
                              {m|│}   {#ffffff/#e40014|✗} nightly-report                        {m|7d ago}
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

### D14 activity-140x40-light

Note: The same desktop frame on a light terminal that answered the background query: every surface takes its light pair. Base: 009 frame M01.
Fills: chrome 0,0,140,1; page 7,0,12,1; selection 0,10,30,2; selection 31,5,51,2; raised 82,2,58,35; chrome 83,4,56,2

```frame id=D14 name=activity-140x40-light cols=140 rows=40 caret=none page=light surfaces=light
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}
{m|───────}{b|━━━━━━━━━━━━}{m|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 need you · 1 working · 1 failed}                  {t| H } {b|hello}  {q|● }{m|1 needs you}
                              {m|│}
 {t| A } archive                  {m|│} {m|Needs you 2}                                        Ship the release?
     {m|Run ended 7d ago}         {m|│} {b|❯} {#000000/#ea580c|●} {b|hello}                                 {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
                              {m|│}     {m|Ship the release?}
 {t| D } digest            {m|7d ago} {m|│}   {#000000/#ea580c|●} digest                                {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {q|●}{m| Which channel?}         {m|│}     {m|Which channel?}                                 {m|by ada}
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
                              {m|│}   {#ffffff/#e40014|✗} nightly-report                        {m|7d ago}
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

### D15 command-menu-140x40

Note: Command menu at 140x40: the menu raised under its rule from the rule to the row above the status row, its selected entry on the selection band across the menu's width, the detail raised above it and the sidebar's shown bot on its band. The list's selection mark is gone while the menu holds the keys, so the list draws no band. Base: 009 frame M13.
Fills: chrome 0,0,140,1; page 7,0,12,1; selection 0,10,30,2; raised 82,2,58,28; chrome 83,4,56,2; raised 31,30,109,7; selection 31,35,109,1

```frame id=D15 name=command-menu-140x40 cols=140 rows=40 caret=36,33 page=dark surfaces=dark
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}
{m|───────}{b|━━━━━━━━━━━━}{m|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 need you · 1 working · 1 failed}                  {t| H } {b|hello}  {q|● }{m|1 needs you}
                              {m|│}
 {t| A } archive                  {m|│} {m|Needs you 2}                                        Ship the release?
     {m|Run ended 7d ago}         {m|│}   {#000000/#ea580c|●} {b|hello}                                 {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
                              {m|│}     {m|Ship the release?}
 {t| D } digest            {m|7d ago} {m|│}   {#000000/#ea580c|●} digest                                {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {q|●}{m| Which channel?}         {m|│}     {m|Which channel?}                                 {m|by ada}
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
                              {m|│}   {#ffffff/#e40014|✗} nightly-report                        {m|7d ago}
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

### D16 help-panel-140x40

Note: Help panel at 140x40: the panel raised under its rule, every key column on the raised pair, the detail raised above it and the sidebar's shown bot on its band. The help panel selects nothing, so it draws no band of its own. Base: 009 frame M17.
Fills: chrome 0,0,140,1; page 7,0,12,1; selection 0,10,30,2; raised 82,2,58,22; chrome 83,4,56,2; raised 31,24,109,13

```frame id=D16 name=help-panel-140x40 cols=140 rows=40 caret=none page=dark surfaces=dark
 {b|bots}   {m|1 }{b|Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 Chat}
{m|───────}{b|━━━━━━━━━━━━}{m|───────────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────────}
 {m|Bots 4}                       {m|│} {m|2 need you · 1 working · 1 failed}                  {t| H } {b|hello}  {q|● }{m|1 needs you}
                              {m|│}
 {t| A } archive                  {m|│} {m|Needs you 2}                                        Ship the release?
     {m|Run ended 7d ago}         {m|│}   {#000000/#ea580c|●} {b|hello}                                 {m|7d ago}   {m|Wants your approval · Alt+2 → inbox}
                              {m|│}     {m|Ship the release?}
 {t| D } digest            {m|7d ago} {m|│}   {#000000/#ea580c|●} digest                                {m|7d ago}   {m|asked 7d ago · 25 Nov 21:12}
     {q|●}{m| Which channel?}         {m|│}     {m|Which channel?}                                 {m|by ada}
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
                              {m|│}   {#ffffff/#e40014|✗} nightly-report                        {m|7d ago}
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

### D17 picker-80x24

Note: The Chat bot picker at 80x24: the top bar on the chrome pair with the Chat tab cut out and the highlighted bot on the selection band across the full width, its `❯` and bold kept. Base: the crate's golden frame `Chat, bot picker 80x24`, with 009's inks.
Fills: chrome 0,0,80,1; page 47,0,8,1; selection 0,6,80,1

```frame id=D17 name=picker-80x24 cols=80 rows=24 caret=none page=dark surfaces=dark
 {b|bots}   {m|1 Activity}   {m|2 Inbox} (2)   {m|3 Routines}   {m|4 }{b|Chat}                   {m|4 bots}
{m|───────────────────────────────────────────────}{b|━━━━━━━━}{m|─────────────────────────}
 choose a bot

   archive
   digest
 {b|❯ hello}
   nightly-report

   The bot you pick is the default bot of its own conversation.











                                                   {q|● }2 need you{m| · Alt+2 → inbox}
 {m|↑↓ select · Enter choose · Esc close}
 {m|Ctrl+C close · Ctrl+D exit}
```

### D18 floor-24x8

Note: The 24x8 floor: the top bar on the chrome pair with the Activity tab cut out, the selected row and its ask on the selection band across the full width, and a chip on each needs-you glyph of the list. Nothing costs a row or a column. Base: 009 frame M10.
Fills: chrome 0,0,24,1; page 0,0,12,1; selection 0,2,24,2

```frame id=D18 name=floor-24x8 cols=24 rows=8 caret=none page=dark surfaces=dark
 {m|1 }{b|Activity}  {b|2}  {m|3}  {m|4}
{b|━━━━━━━━━━━━}{m|────────────}
 {b|❯} {#000000/#ea580c|●} {b|hello}       {m|7d ago}
     {m|Ship the release?}
   {#000000/#ea580c|●} digest      {m|7d ago}
   {q|● }2 need you{m| · Alt+2}
 {m|Alt+1..4 tabs}
 {m|? help · Ctrl+D exit}
```
