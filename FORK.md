# What this fork adds

The settings are in *Settings → Bar* (what is on the bar, and where) and *Settings → Areas of the bar* (how each part looks and acts).

## In short

Satinbar is based on [Smooth](https://github.com/fursonek/smooth) by fursonek, version 0.7.1. Everything on this page was added or changed here since December 2026.

**The bar**

- *Settings → Bar* has three columns, left, middle and right. Drag things between them, add them and take them off.
- Each part has its own background, colour, spacing and action under the pointer. Many can have another icon.
- One strip of glass can lie behind the whole bar, and the bar can be lower or higher.
- Each screen has its own size, and can show only the apps that are open on it.
- Folders of apps, on an island of their own or among the pinned apps. A folder can find its apps by itself.
- Blank space to put between things, and the weather in a corner of its own.
- A pill shows only the parts you choose. The disk pill can show free space, used space or activity.
- Icons of background programs can be pinned to the bar and put in order. Each is either on the bar or behind the arrow, never both.
- Panels open above the bar, so the bar stays in sight.

**Quick settings**

- Nine boxes that you choose in *Settings → Quick settings*. A box can open any program, shortcut, file or address, switch something in Home
  Assistant, mute the microphone, change to a bar for games, show the model on this PC, or do what the usual ones do. Each can have its own name and icon.
- The *Sound* box chooses speakers and microphones.
- The speaker in the volume slider mutes. The sun in the brightness slider switches between automatic and by hand.
- Brightness for every screen at once or one by one, also by the time of day. Screens that take no orders over their cable are dimmed as well.
- The arrow by the volume opens a mixer with every app.

**The pill and notifications**

- Choose what a click on the pill opens on: notifications, the stash, the to-do list, or what was there before.
- Focus lasts 30 minutes.
- The dot in the quiet pill shows only while there are notifications.
- Notifications reach the pill in under a second. One you cleared stays away.
- An event in the pill can be sent away with its ×.
- [Programs can show their status](#programs-that-say-what-they-are-doing) in the pill for as long as they are busy.
- The chat button can be a part of the pill.
- The quiet pill can show what comes next, the date, a greeting or your own words.
- While a game fills one screen, the volume shows on the bar of the other.
- The volume keys work with the GoXLR-Sonar bridge, once you switch that on.

**Start, calendar and settings**

- Start lists apps in the folders Windows has, and puts away tools and what you rarely use.
- Pinned apps and recent files can stand beside the list of all apps. Their width, icon size, rows and columns are up to you.
- Apps you put away or brought back by hand are listed in the settings, each with a way back.
- A right click on Start offers the Task Manager, Installed apps, *Restart Explorer* and more. [Argus](https://github.com/Ray-lea/Argus) can take the place of the Task Manager, and [Arke](https://github.com/Koimsurai/Arke) that of the file explorer.
- The calendar has a panel of its own, and takes in Google Calendar by its secret address.
- Settings open in a window. Every row of colours has a colour wheel.

**AI, only if you add a model**

- Models from OpenAI, Claude, Codex, OpenRouter, Gemini, Azure, Groq, Together AI, or on your own PC with Ollama, LM Studio or Unsloth. Windows keeps the keys.
- A chat with earlier conversations, in a panel or a window, with a button beside the pill.
- Ask from the pill or from Start, about a picture, about what you copied, or for a summary of your notifications.
- A pill for the model on this PC: what is loaded, how full the graphics card is, how fast it answers, and a button to stop it.
- Limits of Claude, Grok and Antigravity on the bar, next to those of Codex and T3 Code.

**Your own**

- Modes: a bar for each thing you do, by hand or when a game starts.
- Themes: save the look as a file, open one, or have a model make one.
- Pills that show what an address or a script says, also from Home Assistant. A model can make one for you.

## The parts of the bar

| Name | What it holds |
|---|---|
| Folder shortcuts | Your folders of apps |
| Pinned apps | The Start button, pinned and open apps |
| Pills | Memory, processor, disks, network, AI limits, GitHub, screen time, wallpaper |
| Dynamic pill | Music, notifications, timers, what comes next |
| System tray shortcuts | Icons of programs in the background |
| System tray | Weather, network, sound, date and time |

Each has its own alignment (left, center, right), background (glass, shaded, colour, outline, none) and action under the pointer (highlight, zoom, rise). The pills share one look; open a pill to give it its own. Folders, pills, the Start button and the tray arrow can have another icon.

- **Arrange.** *Settings → Bar* has a column for the left, the middle and the right. Drag things up, down and across, press + to add to a column and × to take off. Or drag the parts on the bar itself.
- **Padding.** Blank space. Add as much as you like; right-click it to remove it.
- **Folders.** Press + in a folder to look for apps. *What is this folder for?* finds the apps that fit, and does so again when you install more. What you take out stays out. *Something else…* asks a model.
  A folder can also stand among the pinned apps: right-click it, choose *Put next to the Start button*, then drag it where you like.
- **Task Manager.** *Settings → Advanced* has a row for it: *Windows*, *Argus* or *Another one…*. [Argus](https://github.com/Ray-lea/Argus) is there once it is on this PC, and a button installs it with winget. It is not part of Satinbar.
- **File manager.** The row below does the same with [Arke](https://github.com/Koimsurai/Arke). If it is not on this PC, a button leads to its download page; winget does not have it. It is not part of Satinbar.
- **Opacity.** *Settings → Appearance* has two sliders in place of Tint. *Bar opacity* goes from clear (0%) to solid (100%). *Window opacity* is for Home, Settings, Start and the menus, and stops at 30%, so their text can be read. Neither does anything while the background is Solid.
- **Layouts.** *Settings → Bar* draws your bar in each ready-made layout. Click a drawing to change to it, and *Your own* to go back.
- **System tray shortcuts.** Click the arrow and pin the icons you want to keep in view. A pinned icon leaves the list behind the arrow; Shift and a right click on it brings it back there. Each goes by the name of its program.
- **Weather in a corner.** *Settings → Areas of the bar → Weather → Show on the bar* takes it away from the clock and puts it at the far left. Drag it anywhere else you like.
- **Calendar.** Click the date and time.
- **Google Calendar** needs no sign-in: in the [settings of Google Calendar](https://calendar.google.com/calendar/u/0/r/settings), click your calendar, copy the *Secret address in iCal format*, and paste it in *Settings → Weather and accounts → Add a calendar*. Whoever has that address can read the calendar, so keep it to yourself.
- **Height** and **Full background** are in *Settings → Bar*. A lower bar first loses the space around the icons, and only then do the icons shrink.
- **Space between items** is in *Settings → Bar* too. Less of it takes the gaps first, then the space within each part.
- **Start** lists your apps with the folders Windows has, or as tiles. *Only useful apps* puts away Windows tools, helpers, and what you have not used for a month; one click on *Tools and rarely used* shows them. A right click on an app puts it away or brings it back. A model can sort too: it gets the names of your apps, and only when you press *Sort*. All of it is in *Settings → Start and search*.
- **Pinned and recent beside all apps.** *Settings → Start and search → Layout of Start* puts them on a panel of their own at the side, or back above the list. There you set the width of the panel and, for each of the two, icon size, rows and columns. Small tiles show no names; point at one to see it.
- **Where Start opens.** At its button, unless you choose the pill or the middle of the screen in *Settings → Start and search*.
- **A wide pill.** *Settings → Dynamic pill → Keep it wide* gives the pill the width the volume needs at all times. Then nothing moves when you turn the wheel. Off at first.
- **Your own layout.** *Settings → Bar → Islands* moves everything on the bar when you choose *Middle* or *As in Windows*. *Your own*, beside them, brings back the places you had. It does so after *Reset the layout* too.
- **Different from the original.** *Settings → Advanced* has switches for some things this fork does its own way: where Start opens, what the pill opens on, and the side panel in Start.
- **Your own choices.** The same page lists every app you put away or brought back by hand. Open the row to undo a single one.
- **Size on each screen** is in *Settings → General*, when you have more than one.
- **Alignment of a pill.** *Default* follows the Pills category; left, center or right is for that pill alone.
- **Spacing** sets how close the icons or pills of a category stand.
- **Any colour.** The last circle of every row of colours opens a colour wheel.
- **Right click on Start** offers Installed apps, Task Manager and more. Tick what you want in *Settings → Start and search*.
- **Settings** is a window with a button on the bar: drag it by its heading. Other windows can cover it, and it stays open until you close it.
- **Pop-ups** open above the bar, out of what you clicked, so the bar stays in sight.
- **Tray icons** on the bar can be dragged into another order. The open tray stays when you end an app from its menu; a click outside closes it.
- **The boxes of quick settings.** *Settings → Quick settings*, or a right click on a box. Choose what each does, its name and its icon.
  *Open anything* takes a program, a shortcut, a script, a folder or an address. *Game mode* changes to another bar and back; the first click makes a simpler one if you have none.
- **Boxes for Home Assistant.** Enter its address and a long-lived access token (in Home Assistant: your profile, Security). Then look for a light, a scene or a script by name. Windows keeps the token; the settings file does not hold it.
- **Mute microphone** is one of the boxes. It mutes the microphone in Windows, so for every program at once.
- **Brightness.** The slider sets every screen. The sun at its start switches between automatic and by hand. The clock at its end opens a slider for each screen and *By the time of day*: how bright by day and by night, and when each begins. A screen that takes no orders over its cable gets a dark layer instead, which screenshots leave out.
- **Edit a pill.** Right-click one to choose what it shows: the processor without its graph, or memory and disk with only a percentage. *Edit* leads to the rest of its settings.
- **Speakers and microphones.** The *Sound* box chooses which ones Windows uses. The speaker at the start of the volume slider mutes, and the arrow at its end opens the volume of each app.
- **GoXLR-Sonar bridge.** *Settings → Advanced* has a switch for it, off at first. While that bridge runs, the volume keys change nothing in Windows and the pill shows the bridge's overall volume. When it stops, the keys work as before.
- **The X on the music card** stops the sound and puts the card away until something plays again.

## Modes, themes and your own pills

- **Modes.** *Settings → Modes*. Each has its own bar, pinned apps and folders. Change it there, with a right click on the bar, or type "gaming mode" in Start. One of them can start with a game and end with it.
- **Themes.** *Settings → Appearance* saves the look as one file, opens such a file, or lets a model make one from your words. *Undo* brings the old look back. The file holds no apps, names or paths.
- **Your own pills.** *Settings → Your own pills*. A pill shows what an address answers or what a script writes first. For JSON, name the value with dots, such as `attributes.temperature`.
- **Let a model make a pill.** On the same page, write what it should show and press *Make it*. If it finds an address on the internet, Satinbar calls it at once and tells the model when it fails, up to three tries. If it writes a script, you see all of it, and it runs only when you press *Try it* or *Save*.
- **Home Assistant.** Press *Add* next to it and end the address with the entity ID, such as `sensor.living_room`. Make a long-lived access token on your profile page there and paste it as the key. Windows keeps the key.
- **Local model.** A pill that shows which model is loaded in Unsloth, Ollama or LM Studio, how full the graphics card is, how fast the last answer came, and a button to stop it. *Settings → Bar* adds it.

## AI limits

- **Claude, Grok and Antigravity.** Switch one on in *Settings → AI limits*. Every 10 minutes Satinbar starts its official program without a window and asks for the limits. That uses up nothing. The page has a button that installs the program with winget if it is missing, and one that signs in, once. The sign-in belongs to that program; Satinbar never sees it.
- **Claude Desktop** has no way to ask it for limits, but it brings Claude Code along, and Satinbar uses that copy. It may still have to be signed in once by itself. Limits come with a paid plan.
- **Codex** and **T3 Code** leave their numbers on this PC, and Satinbar reads them there.

## AI models

*Settings → AI models* adds one in four steps: provider, test, name, save. It knows OpenAI and what works like it, Codex, Claude, OpenRouter, Ollama, LM Studio, Azure OpenAI, Groq, Together AI, Gemini and Unsloth.

- Windows keeps the key in its Credential Manager. It is not in the settings file and not in the log.
- Satinbar asks a model only when you press a button that says so. For a folder it sends your words and the names of your apps. The answer panel says where a question goes.
- **Ask from the pill.** Click the dynamic pill and type: the field at the bottom is ready. *Settings → Dynamic pill* can put it away.
- **Conversations.** Each question opens the chat, with earlier ones on the left. Once a model is set up, a button for it stands just left of the dynamic pill. Take it off in *Settings → Bar* and it stays off. The last hundred stay in `chats.json` on this PC; *Settings → AI models* clears them or stops keeping them.
- **The chat in a window.** The button next to its X gives it a window of its own, with a button on the bar. Put it away with the same button or Escape; the X closes it. The pin keeps its button on the bar for good, just left of the dynamic pill. Drag it elsewhere and it gets words. A chat that was pinned among the apps moves there by itself.
- **The chat button in the pill.** *Settings → Dynamic pill → Chat button in the pill* puts it inside, at the end that does not move when the pill grows.
- **What the pill opens on.** *Settings → Dynamic pill → It opens on*: notifications, stash, to-do list, or what was there before.
- **The dot in the quiet pill** shows only while there are notifications.
- **The quiet pill** says what comes next: an event today, what is to do, or whom to ask. *Settings → Dynamic pill* can make it the date, a greeting or your own words.
- **Not this one.** The × beside an event sends it away from the pill for good. The calendar keeps it. Satinbar remembers a number made of its time and title, not the title.
- **Ask from Start.** Type a question and press Enter.
- **What you copied.** Right-click it: sum up, rewrite, translate. A picture or screenshot has *Ask about it*.
- **What you missed.** *Notifications* has *Sum them up*. Login codes are left out.
- **My day.** Type it in Start: weather, calendar and to-dos. This part needs no model. *Settings → Dynamic pill* can offer it each morning.
- **Plain words.** Type "mute, dark mode, 30-minute timer" in Start. Satinbar knows these words without a model. A model may only suggest the same few things, and you confirm.
- Over plain `http://` it talks only to this PC and your own network.

## Programs that say what they are doing

A program on this PC can put its status in the pill, and it stays until the program ends it. *Settings → Notifications → Status of programs* switches this off.

It opens the named pipe `\\.\pipe\smooth-status-v1` and writes lines of UTF-8 JSON, each ending with a line feed and 1 KB at most:

```json
{"v":1,"type":"status","app":"My program","state":"working","text":"Copying…"}
{"v":1,"type":"end","text":"Done","linger_ms":2000}
```

- `state` is `listening`, `working` or `error`. A new line takes the place of the one before.
- `end` without `text` clears at once. `linger_ms` is 10000 at most.
- Satinbar answers each line with `{"ok":true}` or `{"ok":false,"error":"…"}`. On `false`, or when there is no pipe, show a Windows notification instead.
- When the connection closes without `end`, the status goes at once.
- Only the user who runs Satinbar can open the pipe, and only from this PC.
- The volume, a screenshot, a notification or a login code covers the status for a moment. Then it comes back.

*Settings → Advanced* has a row for Voice Type, a dictation program that uses this. It says whether it is on this PC and connected. If it is not, *Get it* opens its [download page](https://github.com/jamez243/voice-type/releases/latest). The installer is not signed, so Windows may ask before it runs. Voice Type is not part of Satinbar.

## The name

Satinbar was called Smooth until December 2026, like the original it is based on. What people see has the new name. Inside, the old one stays: the crates, the folder with the settings, the entries in the registry, the pipe and the file that updates bring. Texts keep the name of the original in the source, and `tr` puts ours in its place, so releases of the original still fit.

## Updates

Copies built here look for new versions in this fork, not in the original.

`.github/workflows/follow.yml` runs each night and on every push to `main`:

1. It takes in the newest release of the original, `fursonek/smooth`.
2. If that release changes the same lines as we did, it is left out whole. Our own changes are still published, and the run ends red and names the files until somebody merges them.
3. It runs all tests, builds the program, pushes to `main` and publishes a release.
4. Running copies ask for `smooth.exe`, so every release has the program under that name too, and it answers `--version` with `Smooth`.
5. Satinbar then offers the new version, as it always has.

*Settings → About* shows the day your copy was built and the version of the original it is built on. When the original has a newer one, the pill says so once and the page keeps showing it.

Version 0.5.0 of the original becomes 0.5.1001, 0.5.1002 and so on here, and 0.5.1 becomes 0.5.2001.

These things of the original stay out, because this fork has its own or does without:

- the upright bar at the left or right edge. A setting for it counts as *Bottom*;
- its *Floating panels* switch. Panels always float here;
- its page of tiles for quick settings. What they do can be chosen for the boxes instead.

Tray icons pinned before 0.7 go by the name of their program. Each becomes a pin of its icon when that shows up.

Changes to the original's own workflows are left out. `.github/upstream` holds the last commit taken in.

To settle a clash by hand, fetch the tag, run `git merge <tag>`, fix the files and push. The next run sees that merge.
