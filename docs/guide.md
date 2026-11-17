# Lilt guide

Everything the [README](../README.md) leaves out: how each part works, your data, connecting an
agent, other devices, settings, development and troubleshooting.

## The desktop app

Lilt uses Tauri for its Mac and Windows desktop windows. Both carry the server, web app,
courses and Python measuring helper, so using the installed app needs no developer tools.

From 0.1.8, the desktop app opens a versioned entry page and revalidates its interface files
when loading. An update no longer needs a manual refresh to replace an older cached interface.
Your room choices and other browser preferences stay in the same profile.

### Windows

From the repository root, build with PowerShell:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File desktop/build.ps1
```

The build needs Rust's MSVC toolchain, Visual Studio C++ Build Tools, Bun, Node and uv.
It produces `desktop/dist/Lilt-<version>-x64-setup.exe` on an x64 Windows computer.
Run the installer, then open **Lilt** from Start. It installs for your Windows account;
the installer can install Microsoft's WebView2 runtime if it is missing (internet required).
Local installers are unsigned. Windows may show an unknown-publisher warning.

Your recordings stay in `%USERPROFILE%\Lilt\data` (or `HOME\Lilt\data` when HOME is set),
separate from the installation. `LILT_DATA_DIR` overrides that location. A normal launch can
open an already-running Lilt on port 7878; closing that window leaves the separate server running.
When the app starts its own server, closing Lilt also stops its analysis processes.
Scratch launches with `LILT_DATA_DIR` use another free port.

Allow microphone access for desktop apps in Windows Settings if recording is blocked.
Exports go to your Windows Downloads folder and can be revealed in File Explorer.
**Updates:** from 0.1.2, the released Windows app checks GitHub for a newer version each time it
opens (and from File → Check for updates…, which also opens Settings → Updates). From 0.1.4 it all
happens in Lilt's own window, with no separate updates window: Settings → Updates shows the status
and one button for the next step (**Check for updates**, **Download Lilt 0.1.4**, **Install and
restart**), a progress bar while it downloads, the release notes, and in words why a step couldn't
run. The notice in your notifications follows along (available, downloading with a percentage,
ready to install) and opens Settings → Updates. Install waits until your takes are saved: Lilt
stops its own server, runs the signed installer quietly and opens again. An app attached to a
separately started Lilt (a server you ran yourself) won't install and says so. The updater accepts only a
`Lilt-<version>-x64-setup.exe` from this repository's release of that version, signed with
Lilt's updater key. Versions before 0.1.2 have no updater, so install 0.1.2 once by hand.
Local builds (without `-Release`) say updates are not configured. Your practice data stays
separate from the app files.

### Mac

<a id="the-mac-app"></a>

`desktop/` wraps Lilt in a Mac app (Tauri), so nobody needs Rust, Node, uv or a terminal to use it.
Lilt.app carries the server, the web app, the courses, and its own Python with the measuring
helper (`Contents/Resources/runtime`). Opening it starts the server on this Mac and shows Lilt in
its own window; quitting stops the server.

- **Build it:** `desktop/build.sh` (needs what `./lilt.sh` needs). It makes `desktop/dist/Lilt.app`
  and `desktop/dist/Lilt-<version>-<arch>.dmg` for this Mac's chip (arm64 or x86_64; build on each
  for both). The `.dmg` is about 56 MB, the installed app about 140 MB.
- **Local builds:** the app is signed ad hoc, not with an Apple Developer ID, so macOS blocks the first
  open of a downloaded copy. Open it once, then System Settings → Privacy & Security → **Open
  Anyway**. After that it opens normally. (Signing and notarising with a Developer ID removes this.)
- **Updates:** in a signed release build, open **Settings → Updates**, or **Check for updates…**
  in the Mac menu. Settings shows your installed app version, the update status and the button for
  the next step, as on Windows; there is no separate updates window.
  Lilt also checks quietly when it opens. An available version appears in **Notification Center**;
  choose the notice to open Settings → Updates. Reading or clearing it is remembered in this browser for
  that version, so another check or completed download does not make it unread again. A newer
  version gets its own notice. There is no sound, pop-up or system notification.
  Read the release notes, choose
  **Download Lilt <version>**, then **Install and restart**. Downloads are verified before
  installation; checks alone never install anything. Finish recording and saving first. If a take
  is still saving, the download stays ready while you finish. Leaving Settings leaves a download
  running; the notice shows its progress. A normal Quit waits during replacement.
  If an older unfinished take blocks an update, review it in **Recordings** and finish saving
  or remove it there. Restarting does not discard unfinished takes, even empty ones.
  The app, server, Python helper and bundled content update together; your data folder stays
  separate. A window attached to a separately started server cannot install an update: quit
  both and open the installed Mac app first. Local ad-hoc builds say updates are not configured.
  Browser users see the **Web version** and an explanation in Settings rather than an install button.
  Existing builds need one manual installation of the first updater-enabled signed release.
  Release credentials, the manual draft workflow and Mac acceptance checks are described in
  [Desktop releases](desktop-releases.md). The 0.1.5 Mac app (Apple silicon only) is signed, notarized
  and on the release page; its self-update has not yet been tried from one signed version to the next.
- **Your data:** `~/Lilt/data`, the same folder `./lilt.sh` uses, so both share one desk. If a Lilt
  is already running on port 7878, the app opens that one instead of starting a second. Otherwise
  it runs on 7878, or any free port when 7878 is taken. With `LILT_DATA_DIR` set it always runs its
  own server on that folder. The server's log is `~/Lilt/logs/lilt-app.log`.
- **In the window:** macOS asks once for the microphone. Links to other sites open in your browser.
  Export all saves to Downloads and shows it in Finder. Continue with ChatGPT signs in in your
  browser; come back to Lilt and Settings shows you connected. Spotify playback needs a browser
  that plays protected audio, which the app's window doesn't, so play Spotify from Lilt in a browser.

## Running in Docker

- **Where your data lives:** in `./lilt-data` on the host, bind-mounted to `/data`. Recordings live on
  the Docker host, which may not be the phone you recorded on.
- **Ports:** the port is published to `127.0.0.1` only. Inside the container Lilt listens on `0.0.0.0`.
- **Restarts:** the container restarts unless you stop it, and `docker compose ps` shows its health.
- **Recreating the container:** `docker compose down && docker compose up -d` keeps everything, because
  the files stay in `./lilt-data`. A bind mount gives persistence, not a backup.
- **First build:** on Apple Silicon, the first build compiles Parselmouth from source, because there
  are no Linux ARM wheels. It takes a few minutes and is cached afterwards.

## Using it

**Finding your way around.** The first time you visit the room, a small hint explains how to
click things to use them and hold to change their look. On a touch screen, tap instead of click;
the room shortcuts keep the controls within reach. Choose **Got it** to dismiss the hint in this
browser, or bring it back with **Make it yours → Show room tips**. The hint steps beside today's
cards, or above them on a narrow window, so it never covers them. Hover over an object or focus
it with the keyboard for its action label. Escape dismisses a label or the room hint.

**Make the room yours.** Choose **Make it yours** in the room's top bar. Follow the time of
day or keep Morning, Daylight, Sunset or Night; slide Warmth toward cool or warm; switch the
fairy lights on or off; and choose pictures independently for the main and side monitors. Automatic fairy lights
keep their usual response to finishing today's cards. Changes show immediately and are saved
in this browser. **Reset room** returns the original colors, artwork and automatic lighting.
The panel closes with Escape or a click outside. Your bed, computer, microphone and animated
cat stay in the original illustration. The experimental 3D views have been removed.

**Closing windows.** An app window on the computer (Courses, Exercises and the like) closes with
its red light or Escape; Settings also closes with a click outside, and when you go to another
page. On a phone, where the red light is small, each has a **Done** button at the top right.

**Choose your cat.** In **Make it yours → Your companion → Choose your cat**, choose the original
sleepy black-and-white cat, a soft grey-and-white **Dilute tuxedo**, **Ginger tabby**, **Siamese** or
**Fluffy white** companion. Each keeps the curled sleeping pose and room light, with soft breathing,
an occasional sleepy stretch, a little ear flick and a gentle tail-tip swish. The paws stay on the blanket and the
outline follows the movement. Your system's reduced-motion preference keeps the cat still.
Hover or focus the cat to outline its whole shape. Click to pet it; press and hold briefly to open
the compact picker. Enter or Space pets the focused cat. Make it yours also opens the choices
without holding. **Pet the cat** inside the picker closes it and brings back the purr and hearts.
Your choice stays in this browser and survives Reset layout. A failed image keeps the previous
cat, or uses the original on a fresh visit, with Try again in the picker. The same picker works
on phones even when the cat is outside the cropped room view.

**Choose your accent color.** In **Make it yours → Accent color**, choose a preset or open
**Custom color** for a picker. You can also type a three- or six-digit hex color and press Enter
or leave the field to apply it. The same controls are in **Settings → Appearance**. Controls,
highlights and pitch charts update immediately; shades adjust for light and dark backgrounds.
Your choice stays in this browser and follows you between Lilt's pages. **Reset to orange**
changes only the accent; **Reset room** also restores it. If browser storage is unavailable,
the color works for the visit and a note explains it could not be saved. Room paintings and
recording, warning and success colors keep their original colors.

**Put something on your screens.** Under **Main monitor** or **Side monitor**, choose
**Picture**, **GIF** or **Video** to pick a local file. Each screen keeps its own upload,
preview and Play/Pause control. Videos loop silently; pausing a GIF shows a still, and
Play restarts it. Picture uploads are still images, including animated PNG/WebP files.
You can try a built-in picture and choose **Use upload** to return, or **Remove** it.
Pictures fill the painted screen edge to edge. **Sleepy cat** uses a tighter crop to keep
the pale wall beside the cat out of view.
Choose PNG/JPG/WebP, GIF, or a playable MP4/WebM, up to 25 MB and 4096 × 4096 pixels.
Reduced motion starts with a still until you press Play. Motion pauses while you are
inside the desk or the browser tab is hidden.

These files stay in this browser for this Lilt address; they are not sent to the server
or added to Photos. Clearing browser storage can remove them; choose the file again if
that happens. **Reset room** removes both uploads. **Reset layout** only moves widgets.

The room artwork has a quieter second pass: fewer repeated trinkets, clearer recording
equipment and furniture, and matching morning/day/sunset/night versions. Night keeps the
bed and desk visible in warm lamplight. The cat is a complete transparent cutout on empty
bedding, with gentle breathing instead of separate rotating tail/ear pieces. It still
responds when you pet it. On wide displays the camera includes the whole cat when the
computer can also fit. Both monitor choices save independently; older side-monitor choices
are preserved. Artwork provenance and prompts live in `web/public/room/CREDITS.md`.

**Use the things on your desk.** The small left monitor is now a cassette music player;
the main and right monitors keep their own picture choices. Click the player for compact Music
controls, like opening the tea mug: the metallic CD and its cover art, a mood menu, playback and volume
controls, and the existing Spotify option. The small dialog stays over your current view;
opening Music doesn't enter the computer or start playback. Close it, press Escape or click outside;
music continues. The CD spins during playback and rests when paused, while the mic is on,
when closed or hidden, and with reduced motion. **Change player** changes only the room's
boombox, radio or record-player artwork; the CD controls stay the same. Hold the painted player
to open those choices directly; a short click keeps them folded away.
The compact player in the top bar shows your selection and play/pause; click
the artwork or title to reopen Music, including when paused. Click the camera for Photos; hold it
to choose Classic black, Silver film, Cream instant or Sage compact.
Click the microphone for Practice; hold it to choose Original black, Warm cream, Soft sage or
Brushed silver. Practice opens the same Home as sitting down at the computer. Both monitor frames have
independent choices: **Cream retro** has a chunky shell and little buttons, **Sage rounded** has
soft corners and an oval base, and **Silver studio** has a broad lower bezel and aluminium stand.
The four original finishes are still available. Hold a frame or stand, or open **Make it yours → Desk finishes**.
Your screen pictures stay in place behind the chosen bezel, and clicking the main screen still enters the computer.
Hover or focus outlines the whole microphone assembly or monitor frame and stand. Choices stay in
this browser, survive Reset layout, and keep the previous artwork if a new finish cannot load.

Hold for about two-thirds of a second, like the cat. Releasing after the picker opens does not
also trigger the object's usual action. Moving away, pressing Escape or leaving the window
cancels a pending hold. **Make it yours** and the room shortcuts remain available; Enter or
Space opens the chair, plant and monitor-frame pickers when those targets have keyboard focus.
The room waits for your saved artwork before first appearing, so refresh no longer flashes the
original objects before replacing them. Later design changes keep the current room visible.
On phones, use **Make it yours → Desk finishes** for these pickers.
Photos/Practice/Music/Plants/Tea/Chair/Coffee/Camera shortcuts keep these actions available even when the objects are cropped;
portrait tablets get the same shortcuts. The default card stack sits in the lower-right
corner and becomes smaller on shorter screens. You can still drag the cards.

The isolated browser check uses the actual painting and controls, with no practice backend:
`cd web && node e2e/room-appearance.mjs [screenshot-folder]`.
Music navigation and playback have a separate isolated check:
`cd web && node e2e/music.mjs [screenshot-folder]`.
Hardware finishes and refresh loading have isolated checks in `e2e/room-hardware.mjs` and
`e2e/room-readiness.mjs`, using private Vite servers and temporary browser storage.
Monitor uploads and playback have an isolated check with locally generated media:
`cd web && node e2e/monitor-media.mjs [screenshot-folder]`.

1. **The room and the desk.** Lilt opens on an illustrated anime room above a city.
   - **Today's cards are a stack** in the corner, one card per practice card left. Swipe the top
     card away (or use the arrow keys) and it tucks in at the back; tap the card on top, or its
     arrow, to practise that one first. The others stay in today's run. The stack deals in when
     the room opens, nudges once to show it can be swiped, and gets shorter as you finish cards.
     Each plain card shows the exercise, its hint (as on Today, without the chapter's "Your
     check-in:") and a Start action. Before finishing or skipping the introduction, it reads
     **Start here** and opens Home. Photos are not used as practice-card covers; the smaller paper stack keeps the content easy to read.
     Built with Motion (springs and drag).
   - **Floating in the room**, over spots in the painting: a
     clock in the window, a sticky note taped to the photo wall, and
     **What's new**: the version you're running (now 0.1) and what came with it, with a dot until
     you've opened it; each item opens the feature. New releases go at the top of
     `web/src/release.ts`.
     The clock shows a different photo each time you come in (cats, galaxies, plants, and any you
     added). Click it for Photos: pick one to keep on the clock, or Shuffle. **Open Photos** there,
     or Photos in the dock, opens the **Photos app**: every picture full size (<kbd>←</kbd>
     <kbd>→</kbd>, <kbd>Esc</kbd>), **Add photos** (or drop them in), Show on the clock, and delete.
     A photo you add is shrunk to at most 1600 pixels before it's sent, which also drops the
     camera's hidden details such as location, and is kept in `<data>/photos`; deleting it removes
     the file (and logs it in `deletions.jsonl`). Deleting one of Lilt's own only hides it, until
     Restore.
     The note starts as your goal; click it to write anything (up to 280 characters), click away to keep it. It's saved on
     the server (`room_note` in the profile). While you write, a small tray under it picks its paper (butter, peach,
     blush, lilac, sky or mint) and its washi tape (pink stripes, mint dots, lilac gingham, blue grid, kraft paper or
     confetti), its writing (neat, or handwritten in Caveat), and the round handle at its top-right corner resizes
     it (drag it, or use the arrow keys). Its look stays in this browser (`lilt.room.note`); **Back to the original
     note** puts back the yellow note with pink tape. **Add a second note** puts another beside it (blush, mint dots,
     handwritten to start), saved as `room_note_2`; **Take this note down** removes it, asking once more if it has
     words on it. **Drag either one anywhere**; it remembers its spot
     in the painting (in this browser). Today's cards move too: drag the small grip under the pile
     (swiping the cards still flips through them). **Reset layout** in the menu bar puts
     everything back and stays available after resetting (a reset-arrow icon on phones).
     **Tea break** opens from the painted mug on the desk, left of the keyboard. Click it to start
     a **3, 5 or 10 minute** break. Hold it, or open **Change mug** in the controls, to choose shaded
     cream stoneware, sage, blue stripes or sleepy cat. The cup stays in its painted spot and follows the room's light. Faint curls of steam
     drift from the idle cup; they grow fuller while the timer runs, rising and fading gently.
     When it ends, the steam settles and the controls and hover/focus cue quietly say
     “Whenever you're ready.” **End break** clears the timer whenever you like. An optional soft
     clink is off by default and only plays if this room is focused when the break finishes,
     never during recording. Returning later or reloading an expired timer stays quiet.
     The mug, duration and deadline stay in this browser (`lilt.room.tea`; the clink choice uses
     `lilt.room.tea.clink`). Reloading, leaving the room or a sleeping computer doesn't restart
     the countdown. Reset layout leaves the cup, timer and mug choice alone. On smaller screens,
     **Tea** in the room shortcuts opens the same controls. Reduced motion keeps its steam still.
     If artwork can't load, the previous cup stays visible and **Try again** retries the choice.
     No timer data is sent to the server or included in practice backups.
     Hover or keyboard-focus the mug, plant or music player to see a pale-blue outline around
     its current design, like the chair. The plant's outline follows its growing leaves; the
     player stays behind the chair. The outline hides while the object's controls are open.
     Hold the **painted floor plant beside the drawers** to choose **Ficus, Monstera, Fern or Jade plant**.
     Its shaded artwork is part of the room, follows the room's lighting, and subtly grows with
     each day you practise. The pot stays fixed; a fresh week says **A new week** in the picker.
     Your choice stays in this browser (`lilt.room.plant`), including after Reset layout, and
     doesn't change your practice data. It replaces the old floating weekly tile and stays anchored
     beside the drawers. On smaller screens, **Plants** in the room shortcuts opens the same picker.
     **Done**, <kbd>Esc</kbd> or a click outside closes the picker. If the browser cannot save,
     the choice still works for this visit and the picker tells you it won't be kept. If artwork
     can't load, the previous plant stays visible and **Try again** retries the choice.
     Widgets near an edge slide inward rather than disappear. On smaller or squarer screens they
     shrink a little, and one still at home slides just clear of its neighbours and of the Photos,
     Practice, Music, Plants and Tea shortcuts under the menu bar. A widget whose spot
     is cropped off a small screen steps aside; a phone keeps the stack and room shortcuts.
   - Or click the **computer** itself (it glows; point at it to see how many cards are waiting), or press
     <kbd>Enter</kbd>: you sit down and the selected course's **Home** opens,
     with an explanation of Lilt and a skippable introduction. **Go to Today** opens the daily
     cards; **Up next** lets you choose which card to practise first.
   The camera pushes into the monitor and its screen becomes a small macOS-style desktop. Every part
   of Lilt is an app on it: **Today** (today's cards), **Practice** (the chapters), **Flashcards**,
   **Yarn** (a voice game), **Recordings**, **Courses** and **Photos** in the dock, Settings and the light/dark switch in the menu bar. The theme starts on Auto, following your computer's light or dark setting; Settings › Appearance or the menu-bar button picks a fixed one. In both, the pages you read are warm paper with a warm ink, and their titles are set in the same serif as the practice texts. **Leave desk**
   (or the door in the dock) walks you back out to the room. Sitting down opens the selected
   course's **Home**, with an introduction to Lilt and a skippable first practice. A starting recording and comfortable range are optional.
   The desk's Today widget offers **Welcome to Lilt** while the introduction is unfinished;
   explicit Today links stay available. Once you finish or skip, the widget names the chapter
   today's new cards come from.
   - **The room:** the painting comes in morning, day, sunset and night light and fades between them
     with your clock. Birds cross the windows by day; stars and city lights come out at night. The
     cat sleeps on the bed and breathes; when you arrive it says hello, and tapping
     it gets a purr and hearts. The room animates at about 30 frames a second, at 15 while
     another window has focus, and it stops while Lilt is hidden or minimised. At the desk it
     barely runs. Reduced motion keeps it still.
   - **Lights on when you're done:** once today's cards are finished, the string lights along the
     beam light up one by one and the desk lamp glows warmer. It's a quiet "nice work", never a score.
   - **Menu bar and notifications:** the room and the desk share a macOS-style menu bar (Lilt, what's
     playing, notifications, date and time). The envelope opens a Notification Center from the right
     with a greeting for the time of day. It only holds real things: your feedback is ready, a new
     stage opened, your reminder time, resting today, recordings recovered from a closed page. Never
     streaks or missed days. Read and cleared notifications are remembered in this browser only.
   - **The desk** shows today's practice as a folder (the cards waiting and Start). The clock lives
     in the room as a floating widget you can drag. The weekly plant is part of the painting;
     its picker describes the week's practice days, with "A new week" rather than a zero.
     Music opens from the painted player.
   - **Your chair:** hover or focus the chair to see an outline around its visible shape,
     just like the monitor. Hold the chair, or click **Chair** in the room shortcuts on smaller
     screens, to choose **Mesh & pink throw**, **Cream upholstered**, **Sage padded** or
     **Walnut & cane**. Each stays planted in the room, follows its light and sits in front of
     the music player. Your choice stays in this browser and survives Reset layout. Escape,
     Done or a click outside closes the picker. If artwork cannot load, the previous chair
     stays visible with **Try again**; you can always return to Mesh & pink throw.
   - **Your room player:** open Music from the painted radio or the **Music** room shortcut,
     then expand **Change player**. Choose **Cream cassette, Sage boombox, Walnut radio or
     Record player**. The shaded artwork stays in the desk's radio spot and follows the room's
     light. Each design sits at its own size and angle, with shadows attached to its feet and
     your chosen chair overlapping it in front. Tape reels and the record label turn while music plays; the walnut radio's tuning
     light gently pulses. They stop for paused music, microphone use, hidden tabs and when you
     enter the desk. Reduced motion keeps the details still. The same artwork follows lo-fi or
     Spotify playback; choosing a design doesn't start music or change your source.
     Your choice stays in this browser (`lilt.room.player`) and survives Reset layout. If artwork
     can't load, the previous player stays visible and **Try again** retries it. If storage is
     unavailable, the choice still works for this visit. Closing Music restores keyboard focus
     to its opener, including the phone shortcut or the menu-bar player after resizing.
   - **Lo-fi radio:** seventeen moods, made live in the browser. **Keys and beats** are the original nine
     ("Rain on the window", "Desk lamp", "City at dusk"…) plus "Midnight jazz" with a walking bass.
     **Strings, tines and pads** bring other instruments and places: plucked strings ("Morning coffee",
     "Fireplace"), a music box, a kalimba ("Summer crickets", "Greenhouse") and slow pads ("Sea breeze",
     "Stargazing"), with the sea, a crackling fire, crickets or birdsong around them. Moods live in
     `web/src/desk/moods.ts`; `lofi.ts` plays them. Choose a mood from the compact Music menu. The
     radio has a volume slider and a mute button, remembered in this browser. Nothing is
     downloaded or sent anywhere. The current mood shows in the menu
     bar and on the room. **It pauses itself whenever the microphone is on** (recording or live
     pitch), so music never reaches a take or a pitch reading, then picks up again.
   - Hold **the iced coffee** for a compact picker of **Iced latte, Cold brew, Iced matcha or Strawberry milk**.
     The drink and camera have the same pale-blue hover/focus outline as the other painted objects.
     Choices save in this browser (`lilt.room.coffee` and `lilt.room.camera`) and survive Reset layout.
     Loading failures keep the previous artwork with **Try again**; unavailable storage explains
     that the choice could not be saved. Escape, Done or clicking outside closes each picker.
     A short click on the glass, or **Buy me a coffee** inside its picker, sends hearts up from the glass, has the cat say
     thank you and opens the support page in a new tab. Choosing a drink never opens the link.
     The link retains ⌘/Ctrl-click behaviour; its destination is `COFFEE_URL` in `web/src/room/scene.ts`.
   - The artwork lives in `web/public/room/` (four `room-*-v3.webp` lights and the complete
     `cat-v2.webp` cutout). Swap them for other art of the same size, then re-measure the
     screen targets in `web/src/room/scene.ts` and coffee/camera placement in
     `web/src/room/roomPropOptions.ts`. The look is documented in `DESIGN.md`.
2. **Today** follows the course you opened for practice. **Courses → a course → Practise** opens
   any installed course's home and chapters. The room, desk shortcuts and chapter flashcards remember
   that course in this browser. Other courses use their texts and hints, with Again/Hard/Good/Easy
   ratings to set the next review; no microphone is required. Each course keeps its own history.
   You can read any chapter even before it enters the daily queue. Empty courses and days with no
   cards say so.

   **Recording and guided practice work with every course.** Open **Recordings** for that course's
   audio and a free recorder, or record optionally from a chapter text, daily card or chapter card.
   **Guided practice** uses a course text and its hint, with optional recording and a reflection
   you can save. Resume sessions from Recordings. Completed sessions retain their prompt, hint,
   audio and reflection even if you later edit the course. Recording asks for microphone access
   only when you choose to use it. Other courses save playable audio without voice measurements
   or automated coaching. In **Recordings**, open a recording session to find unfinished takes
   and remove one after recording has stopped. Saved audio can be deleted there too.
   The following extra daily tasks and measurements belong to voice.

   **Voice Today** is your **voice deck**: Anki-style spaced repetition, but for your voice. The deck
   holds the daily reference phrase, any cards due for review, and a couple of new cards (2 a day
   by default, `new_cards_per_day` in the profile). **Start** opens the Practice window: say the
   line, listen back, then rate how it felt: **Again** (later today), **Hard**, **Good** or
   **Easy**. Each button shows when the card will come back (keys 1–4 work too). On a new card,
   Hard brings it back tomorrow, Good in two days and Easy in four. When the deck is done, the
   desk says when the next cards come back in words ("tomorrow", "in 3 days").
   - **One card at a time:** ivory paper by day, charcoal at night, with the exercise and card
     leading; the line above the card says how many are left. Reading tips and **How to
     practise** open when you need them. The read-along highlight follows you while you record
     and clears when you stop.
     **Up next** lets you choose another card before recording; **Practised today** holds
     your completed cards. Record, listen and review stay together below the prompt. Cards
     settle gently into view, with motion disabled when you prefer reduced motion.
   - **The cat comes too:** the room's cat dozes on the top edge of the card, perks up and says
     "i'm listening :3" while you record, and sends up a heart when you stop. It reacts to your
     saying something, never to how it went.
   - **Soft sounds** (Settings → Appearance, off until you turn them on, kept in this browser as
     `lilt.sounds`): a paper rustle as a card is put away, a pencil scratch as you keep a sticky
     note, and a small two-note chime when the deck is done. They're made in the browser
     (`web/src/sounds.ts`), quiet, and never play while the microphone is on or in a hidden tab.
   - **A pile and a slip:** each finished card adds a slip to a small pile by the count. When the
     deck is done, a paper slip says what you said today, chapter by chapter (each card once, no
     ratings); the itemised list stays under **Practised today**. The wording lives in
     `web/src/daySlip.ts`.
   - **Your warm-up opens the deck and the cool-down closes it,** every day, not spaced like the
     other cards and outside the cap. Pick which warm-up (or none) in Practice settings.
   - **Eyes-off takes:** a review of a card you know well (three or more reviews) is eyes-off every
     other time. The live pitch line and numbers stay hidden while you record, you rate by ear, and
     then Lilt shows the pitch. Less feedback while practising helps the skill stick.
   - **Before and after:** about six weeks after your first take of a Start here "before" text, and
     then three weeks after each time you redo it, it comes back in Today ("Not today" puts it off a
     week). Record it again, hear it beside your very first take, and answer three 1–5
     questions (how happy you are with it, whether it sounds like you, how much effort it took),
     kept with the take.
   - **The pitch scale** after each take places it against the average man's and woman's speaking
     pitch, measured from the overlap between them. It also says how the take spread across the
     scale ("About two thirds of what you voiced sat above the overlap, toward the average woman;
     the rest was mostly in the overlap"), counting only the moments with a pitch. Once you have three
     spoken takes in the last seven days (phrases, sentences, passages and prompts, not hums or
     glides), a hollow mark shows where your speaking voice usually sits: the middle of those takes'
     middles. If the analysis suspects octave jumps, found little voice, or the recording was very
     loud or quiet, the scale says its place may be off. It's on unless you turn it off: **Hide this
     scale** under it, or untick "Pitch scale after each take" in Practice settings. These are
     population averages, not targets or a gender test. When a take sits past your saved range in
     the direction you're going, Lilt suggests moving the range to match instead of telling you to
     come back.
   - **Which way** you're taking your voice is yours to choose: higher, lower or still open, on Find
     your starting voice (Day 1) or in Practice settings (`voice_direction` in the profile). Unset
     reads as higher, the course's own direction. Words and Today's cards follow it: a take past your range in
     your direction is offered as your new range ("move your range down to match it" when going
     lower), the other way gets a gentle way back and never a push ("Never press down"), and still
     open offers to widen the range either way. Day 1 says which way you'll move the range later.
     Nothing is measured differently, and the pitch scale is the same for everyone. The main
     chapters are written for a lighter voice; going lower has its own part, **Going lower**, and
     still open has **In between**, for androgynous, nonbinary or undecided voices. Start here says
     which chapters help in any direction and points to both. Going lower, Today's cards come from
     Going lower's four skill chapters straight after the warm-ups, in place of Pitch, Resonance,
     Vocal weight, Articulation, Intonation, Laughs and little sounds and Being heard; still open,
     they come from In between's three chapters in the same place, and the Going lower ones drop
     out too. Higher or unset, the deck is the course's own. A chapter says which way it's for with
     `direction: higher`, `direction: lower` or `direction: open`. Cards keep their progress by id,
     so switching back and forth loses nothing: the other ways' cards wait where you left them.
   - Ratings are your own judgement. Pitch numbers never decide them.
   - The deck is capped at about your session length. Missed days never pile up into a backlog:
     overdue cards just wait their turn.
   - New cards come chapter by chapter. The next chapter's cards open once most of the one before
     feel comfortable (rated Good or Easy twice in a row) or you've recorded most of its texts in
     Practice, and any chapter you've practised in is open, so Today keeps up with where you are.
   - **It hurt or felt strained** pauses that card and your plan until you choose to resume.
   - **Live pitch while recording,** below the card's prompt: the waveform with your
     pitch line over it and your comfortable range as a band, plus the current Hz and note, middle
     pitch, usual range and steadiness. Display only. The chart keeps its size and slides up or
     down to follow your voice when it settles near the top or bottom, so the line stays in view.
   - **Results after each take:** middle pitch, usual range (10th to 90th percentile) and how
     much of the take was voiced, from the Praat analysis, plus the measured contour. With a
     comfortable range saved, one sentence says how much of what you voiced sat in it ("About two
     thirds of what you voiced sat in your range (150–200 Hz); the rest was mostly higher"), counting
     only the moments with a pitch, and the folded summary adds it as "· 68% in your range". It's
     left out with no range or under a second of pitch, and it's a description, never a pass or a
     miss. "Last
     time" on the same card is overlaid only when the comparison check says the two takes are
     comparable; otherwise the reason is shown. The end of the deck lists each card's middle
     pitch and your rating. The numbers describe the recording and never set a rating.
   - The original guided session with coaching feedback is still there: **Guided session with
     feedback** on the Today widget, at `#/guided`, with **Start today** or **Quick check-in**.
     Once today's session is done it says so, how many recordings you saved, and what's next once
     (under Today's feedback); **Open Practice** is a quiet button, since anything more is a bonus.
     The Today widget on the desk offers the same quiet **Open Practice** when its cards are done.
3. A session runs through these steps:
   - microphone check, then a reference phrase (counting 1–10). The check opens with two seconds of
     quiet to hear the room, then asks for a few words. If background sound is within about 20 dB
     of your voice (a tenth of its loudness), close enough to throw off pitch readings, a calm note
     suggests closing a window, turning off a fan or moving closer to the mic, with **Listen to the
     room again**. It never stops you continuing.
   - the exercise, then listening back with a self-check question
   - the reference phrase again, then an optional short unscripted answer
   - a comfort and effort check
4. You then see your recordings marked **Saved**. "Saved" appears only after the server has the
   file on disk. You also get one pointer.
5. On the feedback page:
   - **Hear the moment** plays the exact evidence. A segment is marked only when a measurement
     points to one; a self-report covers the whole take.
   - **Try this** shows a cue from the exercise registry.
   - **Try again** records a new, linked take; the original is never touched.
   - **Compare** puts the original and the retry side by side as an A/B pair.
6. If a pointer doesn't match what you hear or feel, say so. Your note is kept with the review and
   is taken into account next time.
7. **Chapters** are free practice, in the same Practice page. Practice's sidebar is a short list
   of places: Home, Today (with how many cards are left), Chapters, Recordings and Studio, with
   **Back to the desk** and Practice settings at the foot (on a phone they're the row of pills at
   the top, Desk first). Mixtape joins the places once you have your own copy of the course, since
   before that it would only list the chapters again. Practice settings holds your goal, routine
   and range, and links to Lilt's Settings for theme, text size, notifications, AI and backups;
   Settings itself keeps to those general settings. On the Chapters page and in a chapter, every chapter is
   listed under Chapters by part, and the one you're in opens to its texts (a tick once
   practised), so you can jump to any of them. The arrow beside Chapters folds the list away,
   leaving just the chapter you're in, and this browser remembers your choice. **Home** greets
   you. Before your first take it explains what Lilt is, then offers practice; once you have a take, your next step and
   your practice so far come first, with the introduction underneath. Home displays the complete course introduction, including the original
   **Why this exists** story, **Where I’m at**, practice guidance and resources in the voice course. **Your first practice** explains how to begin;
   **Go to Today** skips it. The next four chapters remain available as tiles. **Chapters**
   (`#/studio/chapters`) has the course's cover, then the **Course guide**, then every chapter as a
   tile with its subtitle (the next one outlined, a quiet tick and "Every text practised" once
   you've practised them all; inside the chapter, one plain line says so). **Next
   up** is where you left off: the furthest chapter you've practised in, until about half its texts
   are practised, then the one after it, so skipping a text never pins a chapter as next. Home
   always keeps the introduction available, alongside your practice history when you have recorded. A comfortable range remains optional. A chapter
   has two tabs. **Learn** holds its opening, the video and each step (its name beside what to do), with **Start practising**
   at the end; **Practise** holds its texts in a reading serif. The text you're on opens as a
   sheet with its hint, the recorder and your take; the others wait around it as one-line rows, and
   clicking one brings it forward. A
   chapter you haven't started opens on Learn; one you have, or a link to one of its texts, opens
   on Practise. Pick a text (or press <kbd>↓</kbd>), press record, and the recorder draws your
   pitch live. Under the last text, a quiet **Next chapter** link names the chapter after it,
   whenever you like (nothing has to be finished first); the last chapter links to **All chapters**
   instead. It hides while you record.
   - One recording runs up to **two minutes**. In the last fifteen seconds the recorder says
     "Stops at 2:00 · 12 s left"; then it stops and saves by itself and says "Stopped at 2:00 and
     saved. Record again to carry on." Nothing is lost or cut off without a word
     (`web/src/takeLimit.ts`; `e2e/long-take.mjs` checks it with a full two-minute take).
   - **Show my pitch live** lets you watch without recording.
   - **Play my note · F♯3** (once you have a comfortable range) plays a soft tone for about two
     seconds at the middle of your range, on the nearest note, so you can hum along to it. It never
     ends up in a take: it can't play while the microphone is listening, pressing Record stops it at
     once, and the take waits until its half-second pre-roll is clear of the tone.
   - **Reference notes** beside it opens three more tones to hum along to and compare with, taken
     from the pitch scale's averages and rounded to the nearest note, for your direction. Going
     higher: the top of the overlap, the average woman, and the upper part of her range (E3, G3,
     A♯3). Going lower: the lower part of the average man's range, the average man, and the bottom
     of the overlap (F♯2, A♯2, D3). Still open: the average man, the middle of the overlap and the
     average woman. Each says where it comes from; they're for listening, not targets, and like
     your note they never play while the microphone listens (`web/src/refnotes.ts`).
   - In **Resonance**, **Resonance, going darker** and **Mixing the dials**, while you record, a **darker–brighter strip** sits under the pitch line: the
     coral dot shows whether the sound is brighter or darker than when you started this take (its
     first second of sound is the tick in the middle), with one line in words. Silence and breaths
     leave it where it was. It reads where the sound's energy sits across the spectrum, so it works
     best on a steady sound on one note (a hum, a held vowel, a whisper), not on speech, and it never
     shows an absolute value.
   - Every take is saved. Your last take of the same text appears beside it as an A/B pair, with the
     measured pitch line; click the line to play from that point. Press and drag along a waveform or a
     pitch line to scrub through the take.
   - A take lists the players first, then one plain suggestion, then **I like this one** and your
     note. **More about this take** holds the resonance comparison, **Use this take's range as my
     comfortable range** and **Detailed comparison**; in both resonance chapters it starts open.
     The resonance comparison sets a change against the usual gap between the average man's and
     woman's resonance, about 2.7 semitones ("about a third of the usual gap"). It never places your
     resonance against those averages: Lilt's readings sit about 1.5 semitones above the published
     ones even for a typical voice, so that would mislead (see `analysis/EVALUATION.md`).
   - A chapter's check-in text shows **Then and now** once you've recorded it on two different days:
     your first take and your latest, side by side on one pitch scale, with how many days apart they
     are. On a fresh take, **Leave a note for next time** saves one cue (like "easy start"); the next
     time you open that text, your newest note from an earlier take shows under its hint, with
     **Edit** to change it. Under **More about this take** you can also note the earlier take it's
     compared with. Home's then and now is your daily reference line ("Your daily line, then and
     now"); when it would only repeat a chapter's check-in, Home points to that check-in instead.
   - Hum warm-ups show a **steadiness** meter. The NHS Fife source asks for a smooth sound.
   - **Flashcards** (`#/flashcards`, in the dock, or the Flashcards widget beside the plant in the
     room, which shows the chapter you're on and how far through it you are) opens full screen and
     deals a chapter out as the room's illustrated cards, one at a time: its opening, each step of
     the how-to, its video (from YouTube, so it needs an internet connection; offline the card
     says so), then each text. The chapter's name at the top is a menu of every chapter
     with how far through each you are. Swipe right (or <kbd>→</kbd>, or Got it beside the card) when
     you've got a card, left (<kbd>←</kbd>, Again) to see it again at the back of the pile. Both are
     plain ink, since neither is right or wrong; Undo puts
     the last one back. **A text's card won't swipe until you've recorded it** with Practice's
     recorder, docked below with the live pitch line: then your take is on the card to play, with
     its pitch details, and it swipes. **Tips** on a text's card opens the chapter's steps right
     there. Takes are saved like any chapter take, so they show in Recordings and the chapter's
     progress. Other courses use the same chapter cards with optional recording; their progress stays
     separate in this browser. **Full chapter** opens the selected course at that text;
     <kbd>Esc</kbd> closes Flashcards. Flashcards is apart from Today: nothing
     is rated or scheduled, and where you are in each chapter is kept in this browser. Its counter
     reads "3 of 16 this time": the cards gone through on this pass, not your takes, which stay in
     Recordings and Practice.
     If saved progress is damaged, Lilt keeps the readable card entries and starts fresh for
     anything it cannot read. Duplicate saved entries do not repeat a card.
   - **Yarn** (`#/yarn`, in the dock, or the Ball of yarn card on the desk in the room) is a calm
     voice game: your pitch lifts a woven ball of yarn through an illustrated window-side room while the cat pads after
     it, and loops of yarn drift by to thread it through if you like. Higher floats it up, lower
     lets it down, and the thread it leaves behind is your pitch line. Play by **humming or a lip
     trill** (open **How to play** for the lip-trill instructions) or by
     **speaking** short everyday sentences from the course's phrases chapters (the yarn follows
     the tune and waits between words). It plays in your **comfortable range** (the ends are
     marked with their notes, with room to spare either side); with no range yet, two easy hums,
     a low one and a high one, find one, and you can save it as your comfortable range or keep it
     just for the game. **Hear low and high** plays both ends, and each loop's note can play as
     it comes, while you're quiet. The yarn has a little weight: it eases into a rise, floats down
     when you're quiet and gives a small bounce as it lands, rolling along the floor. The loop
     you're heading for glows softly as your voice lines up with it, and each loop you thread winds
     its colour onto the ball (the last few, newest on top). The ball, its trailing thread and the
     loops are drawn as plied wool, the range ends as a running stitch with paper note tags.
     Humming sometimes brings three loops on a slope or five on a longer, eased glide, joined by a
     faint strand to follow. Speaking deals loops in pairs, the start and end of a sentence: the
     line shown belongs to the pair coming up and matches its tune, rising for a yes/no question
     ("Lifts a little at the end") and falling for most other lines ("Settles at the end");
     **Another line** picks a different line with the same tune. **A soft sound when the yarn
     goes through a loop** (off by default, remembered in this browser) plays a short pluck; the
     yarn ignores the microphone for that moment without dropping. With a screen reader, humming
     describes each loop or glide as it comes near and says when the yarn goes through.
     There's no score, timer or leaderboard: when you stop it says
     how long you kept the yarn afloat and where in your range your voice mostly was, and draws
     the thread you spun across the whole game between the two ends of your range. Every two
     minutes it pauses for a breath; **It hurts or feels strained** stops it with Lilt's rest
     advice. It shows a hint when the room sounds noisy. Nothing is recorded or saved, and the
     lo-fi radio steps aside while you play. Setup is one sheet of paper: how you'd like to play,
     your range, Free play and the start button, with **How to play** and **Sounds** (the two
     sound options) folded underneath. It sits beside the illustration on desktop and below it on
     phones, where the start button shows without scrolling on a tall screen. The sheets, the
     bottom row and the line to say are warm paper with serif titles, like the rest of Lilt, and
     on a phone the bottom row is only its three buttons. The play area stays within a comfortable
     size on ultrawide and 4K displays. Light and dark themes have their own scenery, and reduced
     motion keeps decorative movement still while the yarn continues following your voice.
     The painted room has embroidered curtains, a garden view, a woven rug and a knitting corner.
     A fluffy kitten watches the yarn, reaches when it is nearby, perks up when you thread a
     loop, and curls up when you finish. It trots after the yarn, taking turns between its standing
     and paw-raised poses, and pats the yarn when it lands nearby and now and then while it rests,
     rolling it on a little. Choose **Free play**
     at setup for just your voice, yarn and cat, without loops, their note cues or the threading sound; the choice is
     remembered in this browser. Humming and speaking, breathing breaks and the comfort stop
     work in either style of play.
     <kbd>Esc</kbd> closes it.
8. **Texts** has 205 texts across 26 chapters. Chapters 15–17 are Extras, outside Today: the Reading room (fourteen minute-long passages), Stories (three short stories told in parts) and Articles (nine short non-fiction pieces). The next five are **Going lower**, for a deeper, darker, fuller voice: a start on breath, care and what testosterone does to the voice (with a monthly reading to hear the change), then pitch (an easy spot above the bottom of your range, never pushed down), resonance (a bigger, looser space: a silent open-throat breath, humming while chewing or yawning, yawn into words), vocal weight (full and clear, never pressed, creaky or shouted, and kept as pitch rises) and emphasis (leaning on words with loudness, length and pauses rather than big jumps up, without going flat). Its four skill chapters are Today's cards when Which way is Lower, in place of the chapters aiming lighter; its start stays outside Today, like Start here. Start here and the course guide point there; the sources are NHS Lothian's "Testosterone and voice" and "Where to start", ASHA, the London Gender Identity Clinic's transmasculine group and studies of voice on testosterone. The three after that are **In between**, for a voice that isn't aiming at either end: finding a middle that feels like yours (the overlap as a guide, never a target), mixing the dials (pitch, resonance, weight and melody each set where you like them, with the darker–brighter strip while you record) and moving on purpose (lighter or fuller by situation, and back to home base). With Which way set to Still open they're Today's cards in place of the chapters for one way. The sources are both NHS Lothian guides, ASHA and studies of nonbinary voices and goals (Davies, Papp and Antoni 2015; Merritt 2023; Chadwick et al. 2023; Povinelli, Zhu and Zhao 2025). Long passages show a title and a reading time: setup, warm-ups, looking after your voice, pitch, resonance, vocal weight,
   articulation, intonation, automatic speech, everyday phrases, reading, your own words, laughs and
   little sounds, being heard (carrying a light voice through noise without pushing), and real life. Each chapter explains the technique in a few numbered steps (how to
   find it, how to try it, how to use it in words, what to listen for), then the texts. The second warm-up card is a greeting,
   available in a fresh Today deck on day one. The four setup texts stay outside Today's cards.
   **Looking after your voice** comes straight after Warm-ups (`02-your-voice.md`) and is for every
   direction: the course's voice care in one place (easy in any direction, warm-ups and cool-downs,
   short and often, water and humid air, swallowing instead of clearing, resting rather than
   whispering, noise, reflux, medicines and smoke, the early signs of a tired voice, and when to
   see a GP or a voice specialist), then a gentle check-in of plain questions such as "How does
   your voice feel today?", answered out loud or in your head and never scored. It stays outside
   Today, like Start here. Start here and the course guide link to it, and so does the rest page
   after **It hurts or feels strained** in Today and in a voice chapter's flashcards, when your copy
   of the course has it. The sources are NHS Lothian's "Looking after your voice" leaflet, the NHS
   laryngitis page, NHS Greater Glasgow and Clyde's hoarseness guidance, NIDCD and ASHA.

   The Course guide starts with a short first visit: check the mic, save a starting recording,
   try hum-to-hello and keep one cue. Its listening prompts help you compare one quality at a time
   and choose a smaller next step when a cue is unclear. Three original illustrations show a
   practice corner, a listening nook and a resting cat; these are decorative, not technique diagrams.

   Instructions draw on the linked NHS Fife and NHS Lothian sources; the listening questions, bridge
   phrases and suggested daily loop are Lilt's teaching choices. Existing video links provide
   demonstrations. Dedicated A/B audio clips are still missing, and no clinician has reviewed the
   course or its pacing. All 61 earlier exercise IDs and spoken texts are preserved. Four later
   texts fill common gaps: easy onsets (warm-ups), the little reactions like "mm-hm" and "oh no"
   (automatic speech), and being heard across a busy room or caught off guard (real life).
9. **Comfortable range (optional):** a pitch band you choose. Set it in Settings, or with "use this
   take's range" in a chapter. It is shown as a soft band and is never a gendered zone or a coaching
   target.
10. **The look:** a calm macOS-style desktop inside the painting (see `DESIGN.md`): one font
   (Geist), soft glass windows, black primary buttons, one warm coral accent, and a white record
   button whose red dot turns into a square while recording.
   - **Read-along:** it follows the beat of your syllables in the browser, with no speech recognition
     and nothing sent anywhere. If you speak smoothly, with few dips in loudness, it keeps moving
     while your voice carries on, a little slower than a syllable at a time, and it waits when you
     pause; hums and held sounds count only real beats. It's approximate; tap a word if it loses your place. After a take, your
     measured pitch is drawn under each word.
   - **Theme:** light or dark from the sun/moon button in the menu bar. Fonts (Geist, JetBrains
     Mono, Newsreader for the texts you read) are bundled, so nothing loads from the internet.
11. **Shortcuts:**
   - <kbd>Enter</kbd> in the room sits you down at the desk.
   - <kbd>Space</kbd> starts or stops recording.
   - <kbd>A</kbd> or <kbd>B</kbd> plays a take in an A/B pair.
   - <kbd>↓</kbd> and <kbd>↑</kbd> move between texts in a chapter.

12. **Progress** shows each skill in the task where it was practised, never an overall score.
   **Recordings** (the old History page) has playback, favourites, notes, deletion and export.
   Export all and Measure older takes again appear once there's a take to export or measure.
   **Save a clip to share** (the download button on a recording, or under **More about this take**
   in a chapter) saves a measured take, or the part you choose with From and To, as a WAV file in
   your Downloads, named by day, text and the part saved (`lilt-2026-11-09-market-0m03s-0m15s.wav`).
   **Play this part** plays the very file you'd save. A clip can be up to five minutes; nothing is
   uploaded. The server cuts it from the take's decoded copy (`GET /api/takes/{id}/clip?start=&end=`,
   seconds), never touching the original, and the desktop apps save it to Downloads like Export all.

If you report strain, pain or new hoarseness, the activity is paused and never made harder. If
it persists or keeps coming back, see a voice professional.

### Microphone requirements

- **On this computer:** use `http://localhost` or `http://127.0.0.1`. Browsers allow the microphone
  there.
- **From your phone:** browsers only allow the microphone on a secure (HTTPS) page. See
  [Access from another device](#access-from-another-device).
- **Capture settings:** Lilt asks the browser to turn off echo cancellation, noise suppression and
  automatic gain, and records what the browser reports. A browser accepting that request doesn't prove
  your device applied no processing.
- **Formats:** the browser's supported format is selected automatically. Chrome and Firefox use
  WebM/Opus; tested Safari 26.6.2 selects it too, and its MP4/AAC path is also verified. Older Safari
  versions can fall back to MP4. Original bytes are kept as they were; `analysis.wav` is derived only.
- **One take at a time:** a second take is refused while another is recording in this page, or in
  another tab at the same site address when the browser supports Web Locks. The lock lasts through
  the final audio tail and ends when capture stops. Leaving a recorder finishes its take. Microphone
  checks and live pitch can still run; browsers without Web Locks only get protection within one page.
- **Pitch display:** cleanup protects clear quiet notes and sustained register changes. Brief uncertain
  glitches need consistent neighbouring pitch; quiet steady tones also need weak pitch evidence before
  they are hidden. Cleanup stops at pauses and time gaps and never rewrites saved measurements.

### Data layout

```
<data>/profile.json
<data>/exercises/<id>/v<N>.json
<data>/sessions/<session>/session.json
<data>/sessions/<session>/recordings/<take>/{take.json, original.webm|m4a, original.sha256, analysis.wav}
<data>/sessions/<session>/analyses/<run>.json
<data>/sessions/<session>/reviews/<review>.{json,md,responses.jsonl}
<data>/plans/current.json, plans/history/vNNNNN.json
<data>/jobs/*.json, deletions.jsonl
<data>/photos/photos.json, photos/<id>.{webp,jpg,png,gif}
```

Everything is plain files. There is no database, and the folder alone is enough to rebuild your
whole history.

### Storage overview

Open **Settings → Storage** to see the total size of Lilt's saved files, split into:

- **Recordings & analysis:** original audio, recording chunks and saved analysis files.
- **Photos:** uploaded pictures and the Photos index.
- **Backups & recovery files:** backup ZIPs, safety copies, prepared restores and backup settings.
- **Other saved data:** courses, progress, notes, settings, temporary files and other local app files.

Choose **Refresh** to count again. These are file lengths using 1,024-byte units, not the space
allocated by your drive; files can change while you practise. Linked folders are not followed.
Unreadable files or scan limits produce an **At least** total and a partial-count explanation.
A stalled request times out and offers Refresh; leaving Settings cancels the browser request.

The pane shows the actual data and backup folder paths. **Copy folder path** copies the data
location. In the installed app, **Open data folder** asks the file manager to open it. If the app
is using a separately started server, use the copyable path instead. Browsers also use that path
on the computer running Lilt. Clipboard or folder-opening failures leave the path selectable.

The installed app itself, room media stored only in the browser and downloaded copies elsewhere
are outside these totals. Refreshing the count does not delete or move files.

### Reset all data

In **Settings → Storage**, choose **Reset all data…**, read the warning, then type
**DELETE ALL DATA** and choose **Delete all data**. Cancel leaves everything in place.
This permanently deletes recordings, photos, progress, custom courses, notes, settings,
sign-ins and AI connections, together with Lilt-managed backups and recovery files.
No safety backup is kept. The installed app and bundled courses remain; downloaded or
exported copies elsewhere are not removed.

The reset also clears this browser address's Lilt preferences, room choices and layout,
sticky notes, flashcard progress, saved recording chunks and uploaded monitor media.
Other browser addresses clear their local Lilt data when they next connect. Unrelated
browser data is left alone. A small reset marker and deletion audit remain so old tabs
cannot write their previous data back.

Finish recording, saving, analysis or an update first, and close other Lilt servers or
MCP processes using the same data folder. Reset is available locally, not through remote
AI connections. Keep the window open until Lilt confirms completion. If browser cleanup
is blocked, close other Lilt windows and choose **Retry browser cleanup**; this does not
repeat the server reset. If server cleanup was interrupted, restart Lilt to finish deleting
the old files. Before the reset commits, a failure puts the previous data back; after it
commits, recovery finishes deletion and does not restore the old data.

### Backup and restore

- **In Settings → Backup & restore**, choose **Create backup**, then **Download backup** and
  keep the ZIP somewhere safe. The date means the backup was created; Lilt cannot tell whether
  your browser saved the download. Recording, saving and analysis must finish first.
  The Mac app saves downloads in Downloads and reveals them in Finder; move your copy to your
  preferred backup location afterwards.
- **To restore**, choose a ZIP created in this pane. Lilt checks it and shows its creation date,
  recordings, file count and unpacked size. Tick **Replace my current practice data with this
  backup**, then choose **Restore backup**. This replaces rather than merges your practice data.
  Lilt keeps a safety ZIP of your current data first. After success, download that safety copy
  and choose **Reload Lilt**; reload any other open Lilt windows too.
- Backups include recordings, measurements, reviews and practice notes, custom courses and
  exercises, plans, card progress, Photos and practice settings. Sign-ins, AI connection grants,
  temporary files and backup-management files are excluded. Restoring preserves this computer's
  sign-ins. Sticky-note text is included with the profile. Browser-only choices—including room
  layout, appearance, sticky-note styles and uploaded
  monitor media—stay in that browser and are not included or replaced.
- Backup files contain private material and are not encrypted. Save them to a location you trust.
  Lilt also keeps generated ZIPs in a sibling folder named `.<data-folder-name>.lilt-backups`
  (normally `~/Lilt/.data.lilt-backups`). The latest one remains downloadable in Settings, including
  a safety copy after a restore. These are separate copies; deleting a recording does not remove it
  from an existing backup. There is no automatic backup schedule or automatic ZIP deletion.
- Import accepts only Lilt's versioned backup ZIPs, up to 2 GiB compressed, 8 GiB unpacked,
  100,000 files and 2 GiB per file. Damaged, unsupported or unsafe archives are rejected before
  current data is touched. Individual JSON records and the manifest are limited to 32 MiB.
  Older **Export everything** ZIPs use the manual restore route below.
- Backup and restore are available on this computer, not through remote AI connections. If
  another Lilt server or an MCP process has the same data open, close that process and retry.
  A stale page or buffered recording from before a restore cannot write into restored data;
  rejected buffered audio remains in the browser. If interrupted during replacement, Lilt uses
  its restore journal on startup to recover the previous data or finish a committed restore.
  Direct HTTP clients must send the current `X-Lilt-Generation` response header back on `/api/`
  mutations after a restore. MCP, OAuth protocol and authenticated native update controls keep
  their own admission rules.

The existing export and manual folder-copy routes remain available:

- **Export:** History → **Export everything (.zip)**, or `curl -o lilt.zip http://127.0.0.1:7878/api/export`.
- **Backup:** with Lilt stopped, copy the data folder, for example `rsync -a ~/Lilt/data/ /Volumes/Backup/lilt-data/`.
  Time Machine also covers `~/Lilt`.
- **Restore:** stop Lilt, put the folder (or the unzipped export) back at `LILT_DATA_DIR` (or
  `./lilt-data` for Docker), then start Lilt. Hashes in `original.sha256` let you check the audio.
- **Deletion:** deleting a recording or session in Lilt removes its originals, analysis copies and
  measurements from the data folder. Reviews elsewhere that cite it are either kept and marked "evidence
  deleted" or deleted too; you choose. Exports and backups are separate copies that you must delete
  yourself.

### Your first practice

Sitting down at the room's computer opens the selected course's Home. Home explains Lilt as a
private place for self-directed learning, with an introduction before daily cards. The voice
course shows its complete existing introduction, including the creator story, current progress,
practice guidance, examples, care notes and sources. The full guide is also available on Chapters.
Home and the first-practice walkthrough use the same centered 960px column and page padding as chapters. Paragraphs and lists follow that column too; numbered chapter instructions use the remaining width after their number.
Start/skip controls stay above the full introduction so you can begin without scrolling through it.

**Your first practice** opens four short steps: how practice works, getting comfortable, one
small attempt, and choosing what comes next. The voice introduction starts with unforced
breathing and an optional hum-to-hello from the course, with a reminder to stop for strain.
Other courses introduce their own first chapter without voice instructions. A starting recording
is an optional next step, never a condition for continuing. Home and the introduction do not
warm up the microphone.

**Skip introduction** is available throughout. **Go to Today** on Home also skips an unfinished
introduction. Steps and completed/skipped choices are saved separately for each course in this
browser, independently of recordings. **Read the introduction again** starts a replay at the
beginning; leaving replay midway retains the previous completed/skipped choice. If storage is
blocked, walkthrough choices last for the visit and a message explains that limitation. Clearing
browser data resets these choices; they are not included in practice backups. Direct Today,
chapter and recording links remain available. No chapter has to be completed first.

## MCP (connecting your agent)

Lilt exposes 22 tools, listed below. Arguments are IDs, course ids and syllabus file names only; there is no
filesystem or shell access.

- `voice_get_today_plan`, `voice_list_exercises`, `voice_list_sessions`, `voice_get_session`
- `voice_get_analysis`, `voice_compare_sessions`, `voice_get_progress`, `voice_get_audio_clip`
- `voice_get_deck`: today's card deck, scheduling state and, optionally, the review log
- `voice_save_review`, `voice_set_next_plan`
- `courses_list`: the courses, and whether you use your own copy of each
- `syllabus_list`, `syllabus_read`, `syllabus_compare`, `syllabus_history`: a course's chapters and
  home page, and how your copy differs from the original
- `syllabus_write`, `syllabus_delete`, `syllabus_undo`, `syllabus_reset`: change it
- `syllabus_updates`, `syllabus_apply_updates`: bring in updates to Lilt's original

**Courses, and your own copy.** Lilt holds courses: each a folder in `content/courses/<id>`
with its Markdown (home page, chapters, pictures, audio) and a `course.md` that names it, its kind
of practice, its version, where updates come from, and the sections an AI may never change
(`locked:`). Every installed course opens from Courses and supports optional recording and
guided practice with saved reflections. Voice (`content/courses/voice`) also has voice analysis
and guided coaching feedback. Ask your
agent to rewrite a chapter, add one, or overhaul a course ("make the warm-ups shorter", "add a
chapter of phone-call phrases"); `courses_list` shows the courses, and every syllabus tool takes the
course's id (voice when left out). Changes go to your own copy in `<data>/courses/<id>`; the
original folder is never touched, and the app switches to your copy and says so on the Practice
home page. Every change is checked before it's saved (a file Lilt can't read is refused, and the
course's locked sections can't be changed), kept in `<data>/courses/<id>/.history` with the agent's
note, and can be undone one at a time, or all at once by going back to the original.
`<data>/courses/<id>/.base` keeps the original as it was when your copy was made, for comparing with
later versions of the original. Progress follows the text ids, so a reworded text keeps its history.
(A copy made before courses, in `<data>/syllabus`, moves to `<data>/courses/voice` on start.)

**The Courses app** (the books on the desk's dock, `#/courses`) shows every course: what it is, its
kind of practice, and whether you're using the original or your own copy (with how many changes and
updates waiting). A course's page has your copy's history with each change's note, **Undo last
change**, **Go back to the original** (kept in the history, so Undo brings your copy back), **Review
updates** when the original has changed, its chapters (yours marked), the sections your AI can't
change, and what to ask your AI. The changes themselves come from your AI; the app is where you see
and manage them.

Chapters come first on a course's detail page; each row opens that chapter directly. Course lists
use simple rows, and chapter reading pages keep headings, practice text and hints distinct.
Markdown uses compact paragraph and heading spacing, quiet bordered quotes, scrollable tables
and code blocks, and a separate footnote area. The voice chapter's comfort note spans the reading
column, with a smaller gap above it and less space at the bottom of the page.

Practice, course homes, chapters, guides, practice texts and other courses' guided practice and
recordings pages share one centred 960px column; introductions and Markdown wrap at a reading
width inside it. **Practice texts** (`#/texts`) has Course home above its title, the course note
at a reading width (on a phone, its first lines, where it says to stop if anything strains, with
**Read it all**), and a chapter filter that wraps to show every chapter, scrolling only on a phone. Today's practice uses this centered width too.
Voice exercises stay on the plain reading surface in compact rows, separated by thin rules.
Selecting one moves the recorder
below its text, without adding a panel around it.
Chapters stay centered with their original padding and introduction spacing. Hovering an
exercise also keeps the plain page background.

**In-app Remix is coming soon.** The chapter, course and mixtape screens show a disabled
**Remix · Coming soon** button. The **New chapter** shortcut is also disabled because it relies on
Remix. **Configure your AI settings** opens AI connections, where you can choose ChatGPT, Claude
or another compatible AI app. Connecting an app does not enable in-app Remix yet; external AI
apps can still use Lilt's existing course tools.

**Updates from Lilt.** When Lilt's original changes (a new release, or `git pull` and a rebuild), the
Practice home page says so under the chapters and links to **Updates from Lilt**
(`#/studio/updates`). Each file is compared in pieces: a chapter's details, each text by its id, each
home page section by its heading. A piece the original changed that you hadn't touched comes straight
in; where you both changed it, you see yours and Lilt's new version side by side and pick one; pieces
only you changed stay yours. New chapters in the original come in too. It's one change in the history,
so it can be undone. Keeping yours everywhere is a change too: your files stay as they are, your
version follows the newer original, and Undo brings the choice back. Agents can do the same with `syllabus_updates` and `syllabus_apply_updates`,
asking you where you both changed something.

**HTTP, while Lilt is running.** Use this with Claude Code:

```bash
claude mcp add --transport http lilt http://127.0.0.1:7878/mcp
```

**stdio.** The client starts Lilt itself, against the same data folder:

```json
{ "mcpServers": { "lilt": { "command": "/path/to/lilt/server/target/release/lilt", "args": ["mcp-stdio"],
  "env": { "LILT_DATA_DIR": "/Users/you/Lilt/data", "LILT_CONTENT_DIR": "/path/to/lilt/content" } } } }
```

What the server enforces on writes:

- Reviews must cite takes, analysis runs and self-reports that exist.
- Quoted numbers must match the stored analyses.
- Exercise and cue IDs must be in the registry.
- Prose is screened for hearing claims ("I hear…"), diagnosis, anatomy, and femininity scores.
- Plan updates must name the current plan version.
- A duplicate `idempotency_key` returns the existing review.
- Course changes must leave a course Lilt can load, keep its locked sections (for voice, "Be
  gentle with your voice"), come with a note, and only touch `index.md`, `_about.md`, `_pitch.md`
  or `NN-name.md`.

This screening checks a list of prohibited phrasings. It cannot prove that arbitrary prose is true.

`voice_get_audio_clip` returns a WAV clip as MCP audio content. Tested with Claude Code 2.1.286, the
clip was saved to disk but the model did not hear it, so model-perceived feedback stays disabled.

**Privacy:** what an external agent reads (session details, measurements, notes, audio clips) goes to
that agent's model provider. The optional in-app AI coach sends the conversation, today's plan and
deck, and the five most recent session summaries to OpenAI; it does not send audio. These messages
are held in the current page only and clear when you leave. Local recording and analysis stay local.

## AI coach in Lilt

Open **Settings → AI connections → ChatGPT** at `http://127.0.0.1:7878` and choose **Continue with ChatGPT**.
OpenAI handles sign-in and asks whether to allow Lilt to use an eligible ChatGPT plan. No API key,
public endpoint or tunnel is needed. The coach uses a model from the account's available model list;
its first version answers using read-only practice context and cannot save reviews or change plans.
It does not hear recordings or establish vocal qualities. The server screens certain prohibited
claims, but that screening cannot guarantee the accuracy or safety of arbitrary model prose.

The connection stores credentials with owner-only permissions under the data directory's `.private`
folder. That folder is excluded from Lilt's practice export. **Disconnect** attempts to revoke the
OpenAI session and deletes local credentials; if revocation cannot be confirmed, remove Lilt in
ChatGPT settings. A live ChatGPT sign-in and coach turn must still be verified for your account.

**Settings → Connect your AI** (the sliders icon at the top right) has all of this ready to copy:
the Claude Code command, the Claude Desktop configuration (through `docker exec` when Lilt runs in
Docker), and the address for other apps. It also lists the AI apps that have used Lilt recently,
so you can see a connection worked.

**ChatGPT and other cloud apps** (claude.ai on the web too) can't reach your computer, so they connect
through a public HTTPS tunnel and sign in with OAuth:

1. Run a tunnel to Lilt, for example `cloudflared tunnel --url http://127.0.0.1:7878` (a quick
   tunnel's address changes each time it starts; a named Cloudflare tunnel or Tailscale Funnel keeps
   one), and save its `https://` address in Settings → Connect your AI.
2. In ChatGPT, add a custom MCP server with `https://<your address>/mcp` and OAuth. ChatGPT
   registers itself and opens Lilt's sign-in page.
3. In Lilt's Settings choose **Get a code**, and type it on the sign-in page. Codes are shown only in
   Lilt on your computer, work once, last 10 minutes, and five wrong tries end one.

Through the public address only `/mcp`, `/oauth/*` and `/.well-known/oauth-*` answer, and `/mcp` needs
a signed-in app; the app itself, its API and your recordings answer only on this computer. A request
counts as coming through the tunnel when its host is the saved address or it carries Cloudflare's
`Cf-Connecting-Ip`. Tokens: access for a day, refresh for 90 days and replaced on each use, PKCE (S256)
required, stored only as hashes in `<data>/oauth.json`. **Disconnect** in Settings ends a connection.
From this computer, MCP answers only on local host names (`localhost`, `127.0.0.1`), and still
honours `LILT_MCP_TOKEN` if you set one.

## Access from another device

The default is loopback only. To record on your phone over your LAN:

1. Put Lilt behind HTTPS, for example with Caddy using its internal CA (`tls internal`) or a tunnel
   such as Tailscale Serve. Phones need a secure page to use the microphone.
2. Add authentication at the proxy, such as basic auth or Tailscale identity. Lilt has no login of
   its own.
3. Native: set `LILT_BIND=0.0.0.0:7878` only behind that proxy and firewall. Docker: change the port
   mapping deliberately.
4. Tell Lilt the proxy's host name: `LILT_ALLOWED_HOSTS=lilt.example.ts.net` (comma-separated).
   Lilt answers only on local names (localhost, 127.0.0.1), IP addresses and these names, so a web
   page can't reach it through DNS rebinding.

Lilt blocks cross-site browser requests (by checking the Origin header), but that is not
authentication.

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `LILT_DATA_DIR` | `~/Lilt/data` (`/data` in Docker) | Where everything is stored |
| `LILT_BIND` | `127.0.0.1:7878` (`0.0.0.0:7878` in Docker) | Listen address |
| `LILT_PYTHON` | `analysis/.venv/bin/python` (Windows: `analysis/.venv/Scripts/python.exe`) | Python for the analysis helper; an explicit value overrides the platform default |
| `LILT_CONTENT_DIR` | `content` | Exercise registry and prompts to seed from |
| `LILT_WEB_DIR` | `web/dist` | Built web UI |
| `LILT_MCP_TOKEN` | unset | If set, `/mcp` on this computer requires `Authorization: Bearer <token>` (apps connecting through the public address sign in with OAuth instead) |

The timezone (default `UTC` for a new profile), reminder time, session length and comparison window are
in **Settings**. Changes save automatically; **Saved** confirms your latest edit. If you leave and
reopen Settings while a save is pending, the pane waits for it before loading your settings.
New profiles start with no personal goal or desired voice qualities. Add your goal in Practice
settings and separate the qualities you want with commas, such as `soft, bright`. Existing saved
goals, timezones and plans are kept. Choose your timezone in Settings → Date & time; UTC is a
neutral starting value, not an estimate of your location. The Docker container clock also uses UTC.
The timezone picker lists the zones supported by your browser, plus UTC and your saved zone,
including an older saved name. Each is shown by its place and offset, such as Kuala Lumpur (GMT+8),
grouped by region, and the pane shows the time there now. When your computer is set to a different
zone, a This computer row offers to switch to it in one click; opening Settings never changes your
timezone by itself.
Lilt stores UTC timestamps alongside local dates.

**Settings → About Lilt** shows the version you're running and says plainly how Lilt is made: it's a
one-person project with no budget, the room's artwork (the room, its objects and the cat) was made
with an AI image generator, and the code was written with help from AI coding tools. It invites
artists to redraw any of it, credited by name, through [GitHub issues](https://github.com/G9000/lilt/issues),
and repeats that AI is optional, with a button to AI connections. The prompts behind the room
artwork are in `web/public/room/CREDITS.md`.

**Models:** the optional in-app coach selects from the connected ChatGPT account's model list.
Deterministic practice analysis does not use a cloud model.

## Development and tests

The UI uses Tailwind 4 for the room, practice screens, Settings and the native updater. Shared
theme values keep light/dark appearance and the custom accent consistent. For styling changes,
follow [Tailwind conventions](tailwind.md); `bun run build` also regenerates the updater's CSS.
The UI targets modern browsers supported by Tailwind 4; older Safari is no longer a target.

The repository is a Bun workspace: the root `package.json` includes `web`, and the root
`bun.lock` pins its JavaScript dependencies. Use Bun 1.4.2 and Node 22.18 or later. Bun installs
packages and runs scripts; Node runs Vite and the existing `node:test` suites, including TypeScript
tests. Rust and Python still use Cargo and uv with their own lockfiles.

From the repository root:

```bash
bun install --frozen-lockfile
bun dev            # Rust server on :7878 and web UI on :5173
bun dev:web        # only the UI, when the Rust server is already running
bun dev:server     # only the Rust server, after preparing the Python helper
bun run typecheck
bun run test       # frontend unit tests using Node
bun run build      # static app in web/dist
```

`bun dev` runs both processes with prefixed logs. It installs the locked Python helper environment
with uv and builds the Rust server with Cargo before starting it. Press Ctrl+C to stop both;
if a process fails, Bun stops the other. Rust changes need a restart; the web UI reloads as you edit.
Use `bun dev:web` if Lilt is already running on port 7878. The combined command uses the app's
usual data folder unless you set `LILT_DATA_DIR`.

Use `bun run test`, not `bun test`, to run the project's configured Node test suite. Workspace
scripts also work from `web` (for example, `bun run dev`). To change web dependencies, run
`bun add <package>` or `bun add --dev <package>` there, and commit the root lockfile with the manifest.

Install the analysis environment before running Rust tests: they use the real local Python helper.
From the repository root, `uv sync --locked --project analysis` installs the pinned dependencies
and pytest into `analysis/.venv` on Windows, macOS and Linux. The app and Rust tests select the
interpreter path for the current platform. The lockfile is not updated by this command.

```bash
cd server && cargo fmt --all -- --check
cd server && cargo clippy --all-targets --all-features -- -D warnings
cd server && cargo test --all-targets --all-features  # includes the real analysis helper
cd analysis && uv run --locked pytest      # analysis tests on fixed fixtures
cd analysis && uv run --locked python scripts/evaluate.py   # regenerates EVALUATION.md
cd web && node --test src/pitch.test.ts     # live pitch tracker (YIN) on synthetic tones
cd web && node --test e2e/storage.mjs       # isolated Storage Settings, synthetic sizes and native bridge
cd web && node --test e2e/settings-comparison.mjs  # starts its own test server: delayed saves, typing and comparison switches
cd web && LILT_URL=http://127.0.0.1:5173 node --test e2e/recording-lock.mjs  # Vite running: real browser locks/recorder, fake mic and stubbed API
cd web && LILT_URL=http://127.0.0.1:7979 node e2e/safari.mjs  # disposable test server on :7979; open :5175 in Safari and click each tab's audio button
cd web && node --test src/insight.test.ts   # the note in words after each take
cd web && node --test src/room/scene.test.ts  # room: monitor warp, light blending, zoom box
bun dev:web                                # from the repo root: UI on :5173, server already running on :7878
# Browser end-to-end with Chrome's fake microphone (server running on :7979 with a scratch data dir):
cd web && LILT_URL=http://127.0.0.1:7979 node e2e/flow.mjs /tmp/shots   # MOBILE=1 for phone size
cd web && LILT_URL=http://127.0.0.1:7979 node e2e/practice.mjs /tmp/shots   # the Practice window; needs a fresh data dir
cd web && LILT_URL=http://127.0.0.1:7979 node e2e/flashcards.mjs   # Flashcards: widget, swipes, a text locked until recorded
cd web && node --test src/flashcards.test.ts   # a chapter dealt as cards, and a run through them
cd web && LILT_URL=http://127.0.0.1:7979 node e2e/photos.mjs   # Photos: add, show on the clock, delete, hide and restore
cd web && node --test src/livewindow.test.ts   # the live pitch chart's window: slides towards your voice, never stretches
cd web && node --test src/yarn.test.ts   # Yarn: pitch to height, smoothing, loops, breaks, the words at the end
cd web && LILT_URL=http://127.0.0.1:7979 node e2e/yarn.mjs /tmp/shots   # Yarn: widget, dock, calibration, the yarn follows the voice, speak mode, hurt
```

## Troubleshooting

- **"Microphone access was blocked":** allow the microphone for this site in the browser's site
  settings, or in macOS System Settings → Privacy & Security → Microphone for the browser. Then retry.
- **No mic prompt on your phone:** the page isn't secure (HTTPS). See
  [Access from another device](#access-from-another-device).
- **"Saved · analysis failed":** the audio is safe. Check that `analysis/.venv` exists (`cd analysis && uv sync`),
  then use **Retry analysis** in History. Pending jobs also resume when Lilt restarts.
- **Upload problems:** chunks stay in the browser's IndexedDB until the server confirms them, and
  they're re-sent the next time Lilt opens. The server also recovers interrupted takes at startup and
  labels them "interrupted". Chunks re-sent after that are accepted if the saved take already holds
  them; anything the server turns away (a 4xx reply) fails at once rather than being retried for minutes.
- **Lilt uses a lot of memory while idle:** up to 0.1.4, the room restyled itself on every frame,
  so its window could climb past a gigabyte (several on big screens) just sitting in the room. That's
  fixed in 0.1.5; in an older version, turning on reduced motion in your system settings stops it.
- **Laptop was asleep:** nothing runs while it sleeps. Pending analysis catches up on wake, and
  you'll see at most one reminder, not a backlog.

## Measuring older takes again

When the analysis improves, older takes keep the numbers they were first measured with. **Measure
older takes again** at the bottom of Recordings (or `curl -X POST http://127.0.0.1:7878/api/remeasure`)
re-measures every take analysed with an older method. Each take gets a new analysis run
(`run-<take>-a2.json`, …) and the earlier runs stay on disk, so reviews that cite them keep their
evidence; re-measuring never rewrites feedback you've already read.

## Content and licensing

The practice texts (the chapters and today's text cards) are Markdown files in `content/courses/voice`,
one per chapter, so you can edit them in any editor or as an Obsidian vault without touching code.
[content/courses/voice/README.md](content/courses/voice/README.md) explains the format. Restart Lilt after editing
(with Docker, `docker compose up -d --build`).

The five built-in exercises in `content/exercises` are written for Lilt in its own words. Each one
is based on the idea of an NHS Fife Speech and Language Therapy activity, credited and linked as
"Based on", and none of NHS Fife's text is reproduced, so the repository and the Mac app can be
shared. On 4 November 2026 every course chapter and exercise was compared with the six NHS Fife
pages they cite: no run of six words or more matches, apart from the page titles in the links.
On 16 November 2026 an editorial pass changed ten chapter intros and four hints for clarity and
consistency (listed in `content/courses/voice/README.md`); every id, all front matter and the words
of all 205 texts are unchanged. It was an AI editorial pass, not clinician review. NHS Fife's pages
returned 403 that day, so the comparison above was not re-run against them; the added lines share
no run of six words with NHS Lothian's "Where to start" or "Testosterone and voice".
Keep it that way: write in your own words and link to the source. Versions you already practised
stay in your data folder (`exercises/`), so older takes keep their own wording and scoring. The
status of every exercise is `source_checked`, and no clinician has reviewed them.
