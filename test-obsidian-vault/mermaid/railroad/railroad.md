# Railroad diagrams

## Constructor syntax

### Original in Obsidian

```mermaid
railroad-beta
  title Visitor pass
  pass = sequence(terminal("PASS"), nonterminal("number"), optional(terminal("RETURN")));
  number = oneOrMore(nonterminal("digit"));
  digit = choice(terminal("1"), terminal("2"), terminal("3"));
```

### Expected export

![Expected export](./expected/railroad-beta-1.svg)

### Generated export

![Generated export](./generated/railroad-beta-1.svg)

## EBNF

### Original in Obsidian

```mermaid
railroad-ebnf-beta
  title Shelf code
  code = category, "-", number ;
  category = "A" | "B" | "C" ;
  number = digit, { digit } ;
  digit = "1" | "2" | "3" ;
```

### Expected export

![Expected export](./expected/railroad-ebnf-beta-1.svg)

### Generated export

![Generated export](./generated/railroad-ebnf-beta-1.svg)

## ABNF

### Original in Obsidian

```mermaid
railroad-abnf-beta
  title Tour identifier
  tour-id = "TOUR-" 2DIGIT [ "-" ALPHA ] ;
  seat = 1*2DIGIT ;
```

### Expected export

![Expected export](./expected/railroad-abnf-beta-1.svg)

### Generated export

![Generated export](./generated/railroad-abnf-beta-1.svg)

## PEG

### Original in Obsidian

```mermaid
railroad-peg-beta
  title Exhibit accession
  Accession <- Year "-" Serial ;
  Year <- Digit Digit Digit Digit ;
  Serial <- Digit+ ;
  Digit <- "1" / "2" / "3" ;
```

### Expected export

![Expected export](./expected/railroad-peg-beta-1.svg)

### Generated export

![Generated export](./generated/railroad-peg-beta-1.svg)
