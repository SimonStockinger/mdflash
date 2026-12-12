_Flashcards Format_
flashcards.md

## Usage

`mdflash` opens the current directory

`mdflash "<path-to-directory>"` opens a directory

`mdflash "<path-to-file>"` opens a deck directly

`mdflash -s` / `mdflash --shuffle` shows the cards of each deck in random order (can be combined with a path)

`mdflash -c` / `mdflash --color` uses colors; by default only bold, italic and reversed text are used, which is readable with any terminal theme

Short options can be combined, e.g. `mdflash -sc decks/`

`mdflash --help` prints all options

## Keys

| Screen    | Key                          | Action                                      |
| :-------- | :--------------------------- | :------------------------------------------ |
| Directory | `↑` `↓` / `j` `k`            | Select entry                                |
|           | `g` / `G`                    | First / last entry                          |
|           | `Enter` / `→` / `l`          | Open deck or folder                         |
|           | `Backspace` / `←` / `h`      | Parent folder                               |
| Deck      | `Space` / `Enter`            | Show / hide answer                          |
|           | `→` `j` `n` / `←` `k` `b`    | Next / previous card                        |
|           | `↑` `↓`                      | Scroll card                                 |
|           | `Esc` / `Backspace`          | Back to the directory (quits if opened directly) |
| Both      | `s`                          | Toggle shuffle                              |
|           | `q`                          | Quit                                        |

```markdown
// Metadata
---

tags:

- <tag1>[string?]
- <tag2>[string?]
- <tag3>[string?]
  <date>["YYYY-MM-DD"]
  <author>[string?]

---

# <deck_title>[string]

## <subsection>[string?]

// normal question-answer
<question>[string]::<answer>[string]

// definition: meaning
<question>[defenition]:::<answer>[meaning]

// multiline-answer-block
<question>[String]
?
<multiline-answer-1>
<multiline-answer-2>
<multiline-answer-3>

// Fill-in
<text_before>[string] ==<solution>== <text_after>[string].
```
