# Ophelia's Safe Sanatorium: roadmap 🏥🌸

- 📖 `ROADMAP.md`: the plan as text
- 💻 `IMAGE.md`: how the image for staff computers gets built
- 🖥️ `REAL-PC.md`: how it gets onto the first real PC
- 🌙 `roadmap.pdf`: the same plan, dark and cute
- 🎨 `roadmap.typ`: the source of the PDF

When the plan changes, change `ROADMAP.md` and `roadmap.typ` together.

## Build the PDF

With [devenv](https://devenv.sh) 2.4:

```sh
devenv shell -- build    # roadmap.typ -> roadmap.pdf
devenv shell -- watch    # builds again after every save
```

- ❄️ Typst and the fonts come from nixpkgs unstable. `devenv.lock` pins the exact version.
- 🌱 `devenv update` moves to a newer nixpkgs unstable.
