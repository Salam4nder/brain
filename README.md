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

### help

```bash
brain # Print all of the following

brain help todo

brain help note

brain help remind
```

## Development

Enter the development environment with `nix develop`.

## Lint
`make lint`.


More services to come :-) !!
