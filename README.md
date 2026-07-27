# Snake - João Victor Gouveia do Nascimento

## Decisões

### Rust
Para aprender um pouco mais sobre a linguagem acabei usando rust
ao invés de python, dado que a imutabilidade dos dados é algo
intrínseco a linguagem.

### Position
Optei pot representar as posições do jogo com um novo tipo
_Position_ que contem 2 inteiros, _x_ e _y_ que representam as
coordenadas da posiçao.

### Snake
A Snake também é um tipo que é composto por um vetor de
_Position_ para representar seu corpo e uma _Direction_ que é um
enum que representa as direções.

### State
O jogo é composto de estados que são do tipo _State_, ele é
composto por:
- _status_: O estado do jogo (em andamento ou perdeu).
- _points_: A quantidade de frutas que foram consumidas.
- _step_: Quantos "passos" a snake já deu. (Eu sei que cobras não
  dão passos, não consegui pensar em um nome melhor).
- _fruit_: A posição da fruta.
- _snake_: Representa a snake.
- _limit_: Decidi que não era necessário representar o tabuleiro
  inteiro internamente, somente os elementos e o limite.
- _seed_: Para implementar RNG sem quebrar os padrões da
  programação funcional optei por adicionar uma _seed_. Ela é
  usada em adição os step para gerar números que parecem ser
  aleatórios.

### Crossterm
A "Renderização" do jogo foi implementada com a biblioteca
crossterm. Mas tive problemas para usar ela na VM.
