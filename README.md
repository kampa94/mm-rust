# mm
Un semplice CLI scritto in Rust per salvare ed eseguire "shortcut" (alias) per comandi da terminale.

## Cos'è

`mm` ti permette di associare un nome breve (alias) a un comando (o sequenza di comandi) più lungo, 
e di richiamarlo in seguito senza doverlo riscrivere.

Gli shortcut vengono salvati in un file JSON:
- **locale**: `.mm` nella cartella corrente
- **globale**: `~/.mm_global`

## Installazione

```bash
cargo build --release
```

L'eseguibile sarà disponibile in `target/release/mm`.

```bash
sudo mv target/debug/mm-rust /usr/bin/mm

```

## Utilizzo

### Autocomplete

`mm` può completare i sottocomandi e gli alias locali o globali in Bash, Zsh e Fish. Aggiungi la riga corrispondente al file di configurazione della shell:

```bash
# Bash: ~/.bashrc
eval "$(mm completions bash)"

# Zsh: ~/.zshrc, dopo aver inizializzato compinit
eval "$(mm completions zsh)"

# Fish: ~/.config/fish/config.fish
mm completions fish | source
```

Ricarica la configurazione della shell o apri un nuovo terminale. Premi Tab dopo `mm` per vedere solo gli shortcut (locali e globali); scrivi `-` e premi Tab per vedere i comandi e le opzioni della CLI.

### Comandi e alias brevi

| Comando | Alias breve | Descrizione |
| --- | --- | --- |
| `--add` | `-a` | Aggiunge uno shortcut |
| `--remove` | `-r` | Rimuove uno shortcut |
| `--show` | `-s` | Mostra il comando associato |
| `--list` | `-l` | Elenca gli shortcut |
| `--help` | `-h` | Stampa l'aiuto |

Le vecchie forme senza `--` (`mm add`, `mm list`, ...) non sono più sottocomandi.

### Aggiungere uno shortcut

```bash
mm --add <alias> <comando...>     # oppure: mm -a <alias> <comando...>
```

Esempio:

```bash
mm --add build "cargo build --release"
```

### Eseguire uno shortcut

```bash
mm <alias>
```

Esempio:

```bash
mm build
```

### Parametri richiesti

Inserisci `{{}}` nel comando per indicare i parametri posizionali. Ogni placeholder deve ricevere un argomento; se ne manca uno, `mm` segnala l'errore e non esegue il comando.

```bash
mm --add greet 'echo Ciao {{}}'
mm greet Ada
```

### Mostrare il comando associato a uno shortcut

```bash
mm --show <alias>     # oppure: mm -s <alias>
```

### Elencare tutti gli shortcut

```bash
mm --list             # oppure: mm -l
```

### Rimuovere uno shortcut

```bash
mm --remove <alias>   # oppure: mm -r <alias>
```

### Shortcut globali e locali

Gli shortcut di `~/.mm_global` sono sempre disponibili, anche senza `-g`: non devono essere definiti nel `.mm` della cartella corrente. Esecuzione, `--show`, `--list` e autocomplete vedono sempre l'unione dei due file.

Se uno stesso alias esiste in entrambi i file, **vale quello locale** (`.mm`). La ricerca degli alias è case-sensitive.

```bash
# ~/.mm_global            -> {"hello": "echo {{}}"}
# /home/document/.mm      -> {"goDown": "cd .."}
cd /home/document
mm hello Mondo    # esegue echo Mondo
mm goDown         # esegue cd ..
mm --list         # elenca goDown e hello
```

### Usare il flag globale per scrivere

`-g` / `--global` sceglie solo il file di destinazione di `--add` e `--remove` (`~/.mm_global` invece di `.mm`); non serve per eseguire o consultare gli alias globali:

```bash
mm --global --add deploy ./deploy.sh
mm --global --remove deploy
mm deploy         # si esegue comunque senza -g
```

Aggiungere un alias senza `-g` quando esiste già una versione globale crea un override locale; per rimuovere la versione globale serve `-g`.

## Struttura del progetto
- `main.rs` – entry point, dispatch dei comandi
- `cli.rs` – definizione degli argomenti CLI (tramite `clap`)
- `commands.rs` – logica di add/remove/show/list/execute
- `utils.rs` – funzioni di supporto (espansione path, risoluzione config)

## Note
- Gli shortcut vengono eseguiti tramite `sh -c`, quindi supportano pipe, redirect, ecc. Un `cd` dentro uno shortcut non cambia la directory della shell che ha lanciato `mm`.
- Se il file di configurazione non esiste, viene creato automaticamente al primo utilizzo. Un file globale assente viene semplicemente ignorato.