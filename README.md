# brain

Second brain services that live in your terminal.

## Commands

### note

![note demo](assets/note.gif)

### todo

![todo demo](assets/todo.gif)

### remind

`remind` needs `notify-send` to work!

```bash
brain remind static 'Do the dishes!' -m 5

brain remind timed 'Take out the trash' -s 15
```

```bash
USAGE: todo [SUB COMMAND]

SUB COMMANDS:
    <msg>    - Adds <msg> to your TODOs.
    ls       - List TODOs.
    rm <arg> - Remove one or more TODOs that match ARG.
    clear    - Clear all TODOs.

EXAMPLES:
    todo
    todo vaccuum
    todo rm vaccuum
    todo clear


USAGE: note <PATH> | [SUB COMMAND] [OPTIONS]

SUB COMMANDS:
    read <path>            - Read the contents of a note.
    find <query> [OPTIONS] - Find lines matching <query> in all your notes.

OPTIONS:
    -c: <query> is case sensitive.

EXAMPLES:
    note music/songs.txt 'Actress - Turin'
    note movies/must-see.txt 'Victoria'
    note read music/songs.txt
    note find play
    note find Play -c


USAGE: remind <SUB COMMAND> <title> <unit> <delay>

SUB COMMANDS:
    timed  - Your reminder notification will disappear in 10 seconds.
    static - Your reminder notification will remain until you manually acknowledge it.

EXAMPLES:
    remind timed read -m 15
    remind static dishes -s 10
    remind static laundry -h 2
```

## Development

Enter the development environment with `nix develop`.

## Lint
`make lint`.
