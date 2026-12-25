# What this fork adds

Each part below says what it does, where to find it and what it keeps in
`~/.config/maia/config.json`. Every command named here is also in the palette
(Ctrl+Shift+P), where it can be given a shortcut.

Check for updates and `maia --update` still fetch the original project's releases, which
don't have any of this. To update the fork, pull it and build it again.

- [A terminal under each panel](#a-terminal-under-each-panel)
- [Pitch Black, a theme for OLED screens](#pitch-black-a-theme-for-oled-screens)
- [An accent color for each theme](#an-accent-color-for-each-theme)
- [Extract To…](#extract-to)
- [No window buttons](#no-window-buttons)
- [Several windows](#several-windows)
- [Windows for other apps](#windows-for-other-apps)
- [Every shortcut in Options](#every-shortcut-in-options)
- [The cheatsheet](#the-cheatsheet)

## A terminal under each panel

![Two split panels, each with a terminal of its own](terminals.webp)

Every panel has a terminal button at the right end of its status bar. A click opens a
terminal between that panel's files and its status bar; another click closes it. In a
split window, each panel has its own, so one, some or all of them can have a terminal.

| To | Do this |
|---|---|
| Open, focus or close the active panel's terminal | Ctrl+` |
| Open a bash, a zsh or another installed shell | right-click the button |
| Open one in every panel, or close them all | the button's menu, or Terminal In Every Panel |
| Add another shell as a tab | Ctrl+Shift+T in the terminal |
| Close a shell, switch, find in it | Ctrl+Shift+W, Ctrl+Shift+PageUp/PageDown, Ctrl+Shift+F |
| Resize it | drag its top edge; a double click gives back the usual height |

A terminal follows the folder its own panel shows, but only while the shell waits at its
prompt: nothing is ever typed into a running program. The button asks before it closes a
terminal where a program is still running. Layouts and the last session remember which
panels had a terminal, and shells that are running go on when you switch layout.

Options > Startup & system > Terminal has two choices:

- **Shell**: the login shell, bash, zsh or fish (those installed). In the config file,
  `terminal_shell` also takes the path of any other shell.
- **Terminal in every panel**: Ctrl+` and the button then act on all panels at once, and
  a new split gets a terminal while the others show theirs (`terminal_everywhere`).

Shells run only while a terminal is open: with none, there is no process and no thread.

## Pitch Black, a theme for OLED screens

![Pitch Black with a red accent](pitch-black.webp)

Choose it in Options > Appearance > Color scheme.

- The list, the previews, the terminal and the gaps between them are `#000000`, so those
  pixels are off.
- Rows alternate between pitch black and `#101012`, in the Details, Tree and List views.
  (Alternating row colors in Options turns this off.)
- The sidebar, the path bar, the status bar and the terminal's header are the accent
  color at a tenth of its strength over black. They change with the accent.
- Separator lines and card edges are drawn firmer than in the other themes, so they show
  where both sides are black.

## An accent color for each theme

Options > Appearance > Accent color, or the row at the foot of the theme picker. The first
dot is the theme's own accent, seven more are ready to pick, and the button beside them
takes any color. Each theme keeps the accent chosen for it, and the reset arrow gives its
own back.

The selection follows the accent in themes where it was a tint of it, and is darkened or
lightened until the text on it reads well. Themes with a grey selection keep it. Code
colors stay the theme's.

```json
"accents": { "Pitch Black": "#e5484d", "Nord": "#3fb96b" }
```

## Extract To…

Right-click an archive and choose Extract To… below Extract Here. It opens the same folder
picker as Copy To…, with the folders you used last at the top.

- Type part of a name, or a path, and press Enter on the folder.
- To unpack into a new folder, type its whole path and press Ctrl+Enter: the folder is
  made if the one it goes in exists.
- With several archives selected, all of them go there. Inside an archive, only what is
  selected does.

As with Extract Here, an archive with several things at its top gets a folder of its own,
nothing is overwritten, and Undo takes it back.

## No window buttons

Options > Appearance > Window buttons, off, removes minimize, maximize and close from the
title bar and gives their room to the tabs. It suits Hyprland, sway, i3, awesome and other
tiling window managers. Ctrl+Q still closes the window (`window_buttons`).

## Several windows

Options > Startup & system > Reuse the open window, off, lets every launch of Maia open a
window of its own (`single_instance`). Whatever that setting, Ctrl+N opens the selected
folder in a new window, New Window in the main menu opens one at home, and
`maia --window PATH` does so from a shell.

With several windows open, the first one keeps the session: its tabs and panels come back
at the next start, and the others start at your home folder. An option changed in one
window reaches the others within a few seconds of using them.

## Windows for other apps

![Maia as another app's Open dialog](dialog.webp)

Turn on Options > Startup & system > Default file manager, or run `maia --set-default`.
Other apps then get a small window with just the sidebar, the path bar and the list: no
tabs, splits, terminal or menus.

- **Open and Save dialogs.** An editor's Open, a browser's Upload and the like, through
  the desktop portal. It now comes on with Default file manager; Open and save dialog, in
  the same group, turns it on or off by itself.
- **Folders.** "Show in folder" in a browser (with the file selected), or a folder opened
  from another app. Turn off Own window for other apps to have them as tabs in the open
  window, as before (`apps_own_window`).

Which dialogs come here depends on the app asking the portal for them. Chromium, Electron,
Flatpak apps and GTK 4.18 or later do. The rest need a setting:

| Apps | Setting |
|---|---|
| Firefox | `widget.use-xdg-desktop-portal.file-picker` to `1` in `about:config` |
| GTK 3 | the environment variable `GTK_USE_PORTAL=1` |
| Qt | the environment variable `QT_QPA_PLATFORMTHEME=xdgdesktopportal` |

An app that draws its own dialog, without asking the portal, keeps it: no file manager can
replace that one.

The windows have classes of their own for window rules: `io.github.yappologistic.Maia.Picker`
for the dialogs and `io.github.yappologistic.Maia.Simple` for folders. In Hyprland 0.55 or
later, whose config is Lua, this floats both:

```lua
hl.window_rule({
    match = { class = "io[.]github[.]yappologistic[.]Maia[.](Picker|Simple)" },
    float = true,
})
```

If Maia was already installed, run `maia --install` once more after updating. The launcher
entry has changed: it now tells Maia when a folder comes from another app.

To open such a window yourself: `maia --simple FOLDER`, or `maia --select FILE...` to show
files selected in their folder.

## Every shortcut in Options

![The Shortcuts page of Options](shortcuts.webp)

Options > Shortcuts lists every command with its shortcuts.

- **+** adds one: press the keys. A sequence such as G then H works too; pause or press
  Enter to finish.
- A click on a shortcut removes it.
- If another command has those keys, Maia asks whether to replace them.
- The arrow on a changed row puts that command's own back; Reset every shortcut does so
  for all.
- The search takes a name (`rename`) or keys (`ctrl+shift+n`), to see what they do.

The terminal's own keys can be changed here too; they are marked "in the terminal". Moving
through the list with the arrows, Home, End and the page keys, and Escape, are fixed.

## The cheatsheet

![The cheatsheet beside the files](cheatsheet.webp)

F1 docks the list of shortcuts at the right of the window; F1 again puts it away. It is
not a dialog: the files keep the keyboard, so you go on browsing, typing and selecting
while it is there.

- It shows the shortcuts as they are set now, by category. With the terminal in use, the
  terminal's come first.
- Hold Ctrl, Alt or Shift, and the shortcuts that use it stand out while the rest fade.
- The pencil opens the Shortcuts page.

It is remembered between runs. In a window narrower than 600 points it steps aside for the
files. While a full-screen program such as htop runs in the terminal, F1 goes to that
program.
