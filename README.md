# Zzlepuh

A small desktop app with three logic puzzles and a card game: Bimaru, Nonogram, Calcudoku, and Kon-Tab. There are no ads and nothing to sign into. Open it, pick a game, start playing.

It tracks your stats, and keeps a local leaderboard for each puzzle (Kon-Tab records wins and losses only; PixelArt puzzles are left out of both). Five dark themes, emerald by default. When a new version is out it updates itself the next time you launch.

## Install

Zzlepuh is released for Windows only.

1. Grab the latest `zzlepuh_x.y.z_x64-setup.exe` from the [Releases](https://github.com/sreckoskocilic/zzlepuh/releases) page.
2. Run it. It installs for the current user, so there's no admin prompt.
3. Launch Zzlepuh from the Start menu or desktop shortcut.

That's it. Each time you open the app it checks for a newer release. If there is one, it shows a short update screen with a progress bar, installs it, and restarts. The version it's running is shown at the bottom of the sidebar.

## The games

### Bimaru (Battleship Solitaire)

Find a hidden fleet on a grid from 6×6 up to 12×12, 10×10 by default. The numbers along the edges tell you how many ship parts go in each row and column, and a few cells are revealed to get you started. Ships never touch, not even diagonally. Left-click places a ship part, right-click marks water. The app figures out the shape of each ship from its neighbours, so you just mark where the ships are and it draws the rest.

### Nonogram (Paint by Numbers)

The clues on each row and column are run lengths of filled cells, for example "3 1 2" means a block of three, then one, then two, with at least one gap between them. Fill the right cells and a picture appears. Left-click fills a cell, right-click marks one you know is empty. Sizes go from a quick 5×5 up to a chunky 25×25.

There's also a **PixelArt** mode in the picker. Those are hand-made picture puzzles, listed only by number so the image stays a surprise until you finish. Solve one and it shows you what you drew.

### Calcudoku (KenKen-style)

Fill the grid so every row and column has each number exactly once, like Sudoku. The grid is split into cages with a small label like "12+" or "6×", and the cells in a cage have to combine with that operation to hit the target. Grids run from 4×4 up to 9×9. There's a notes mode for pencil marks and full undo/redo while you work.

### Kon-Tab (Kontra-Tablić)

A card game against the computer, for 2 to 4 players. Play a card to capture cards off the table whose values add up to yours; aces are flexible and can carry the high value. You always take the combination worth the most points, and on a tie the one with the most cards. Scoring runs **backwards** — the lowest score wins, and the first player to reach the target of 51 or 101 loses on the spot. Clearing the whole table is a *tabla*, and it costs you ten. You can rename the opponents if you like.

## Hints and checking

Every puzzle has a **Hint** button and a **Check** button. Check flags all your mistakes so far. Hint points out one wrong cell if you have any, without fixing it; asking again before you touch that cell doesn't count as another hint. With no mistakes, Hint fills in one cell you could have worked out. Use them when you're stuck; skip them if you want a clean solve.

**Reset** clears the board but keeps the clock running.

Every puzzle comes in Easy, Medium and Hard. The biggest sizes (Bimaru 12×12, Nonogram 25×25 Medium and Hard) are prepared in the background after launch, so they stay greyed out for a few seconds until a puzzle is ready.

## Screenshots

![Bimaru](screenshots/bimaru.png)
![Nonogram](screenshots/nonogram.png)
![Calcudoku](screenshots/calcudoku.png)
![Kon-Tab](screenshots/kon-tab.png)