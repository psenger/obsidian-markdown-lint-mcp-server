# Railroad diagrams

## Constructor syntax

```mermaid
railroad-beta
  title Visitor pass
  pass = sequence(terminal("PASS"), nonterminal("number"), optional(terminal("RETURN")));
  number = oneOrMore(nonterminal("digit"));
  digit = choice(terminal("1"), terminal("2"), terminal("3"));
```

## EBNF

```mermaid
railroad-ebnf-beta
  title Shelf code
  code = category, "-", number ;
  category = "A" | "B" | "C" ;
  number = digit, { digit } ;
  digit = "1" | "2" | "3" ;
```

## ABNF

```mermaid
railroad-abnf-beta
  title Tour identifier
  tour-id = "TOUR-" 2DIGIT [ "-" ALPHA ] ;
  seat = 1*2DIGIT ;
```

## PEG

```mermaid
railroad-peg-beta
  title Exhibit accession
  Accession <- Year "-" Serial ;
  Year <- Digit Digit Digit Digit ;
  Serial <- Digit+ ;
  Digit <- "1" / "2" / "3" ;
```
