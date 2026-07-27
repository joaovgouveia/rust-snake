#[derive(Clone, PartialEq)]
pub enum GameStatus {
    Start,
    Running,
    Over,
}

#[derive(Clone, PartialEq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone)]
pub struct Snake {
    pub body: Vec<Position>,
    pub dir: Direction,
}

#[derive(Clone)]
pub struct State {
    pub seed: i64,
    pub step: i32,
    pub points: i32,
    pub status: GameStatus,
    pub snake: Snake,
    pub fruit: Position,
    pub limit: Position,
}

fn initial_snake(limit: &Position) -> Snake {
    let start_x: i32 = limit.x / 2;
    let start_y: i32 = limit.y / 2;

    Snake {
        body: vec![
            Position {x: start_x, y: start_y},
        ],
        dir: Direction::Right,
    }
}

pub fn initial_state(limit: Position, seed: i64) -> State {
    let snake: Snake = initial_snake(&limit);

    State {
        seed,
        step: 0,
        points: 0,
        status: GameStatus::Start,
        fruit: get_pos_from_seed(&0, &limit, &seed),
        snake,
        limit,
    }
}

fn next_pos(pos: &Position, dir: &Direction, limit: &Position) -> Position {
    match dir {
        Direction::Up => Position {
            x: pos.x,
            y: (pos.y - 1).rem_euclid(limit.y),
        },
        Direction::Down => Position {
            x: pos.x,
            y: (pos.y + 1).rem_euclid(limit.y),
        },
        Direction::Left => Position {
            x: (pos.x - 1).rem_euclid(limit.x),
            y: pos.y,
        },
        Direction::Right => Position {
            x: (pos.x + 1).rem_euclid(limit.x),
            y: pos.y,
        },
    }
}

fn will_collide(snake: &Snake, pos: &Position) -> bool {
    let mut temp_snake: Snake = snake.clone();
    temp_snake.body.remove(0);
    temp_snake.body.contains(pos)
}

fn overlap(a: &Position, b: &Position) -> bool {
    a.x == b.x && a.y == b.y
}

fn is_opposite(a: &Direction, b: &Direction) -> bool {
    matches!(
        (a, b),
        (Direction::Up, Direction::Down)
            | (Direction::Down, Direction::Up)
            | (Direction::Left, Direction::Right)
            | (Direction::Right, Direction::Left)
    )
}

fn move_snake(snake: &Snake, new_head: &Position, new_dir: &Direction, grow: bool) -> Snake {
    let mut body: Vec<Position> = snake.body.clone();
    let head: Position = new_head.clone();
    body.push(head);

    if !grow {
        body.remove(0);
    }

    let dir: Direction = if is_opposite(&snake.dir, &new_dir) { 
        snake.dir.clone() 
    } else { 
        new_dir.clone()
    };

    Snake {
        body: body,
        dir: dir,
    }
}

fn simple_hash(n: &i32, limit: &i32, seed: &i64) -> i32 {
    let p: i64 = (*n as i64) * seed;
    p.rem_euclid(*limit as i64) as i32
}

fn get_pos_from_seed(step: &i32, limit: &Position, seed: &i64) -> Position {
    Position {
        x: simple_hash(&step, &limit.x, &seed),
        y: simple_hash(&(*step + 1), &limit.y, &seed),
    }
}

fn get_head(snake: &Snake) -> Position {
    let mut body: Vec<Position> = snake.body.clone();
    body.pop().expect("how did you got here?")
}

pub fn next_state(state: &State, new_dir: Option<&Direction>) -> State {
    if state.status == GameStatus::Over {
        return state.clone();
    }

    let dir: Direction = new_dir.cloned().unwrap_or_else(|| state.snake.dir.clone());
    let new_head: Position = next_pos(&get_head(&state.snake), &dir, &state.limit);
    let ate_the_fruit: bool = overlap(&state.fruit, &new_head);

    let new_status: GameStatus = if will_collide(&state.snake, &new_head) {
        GameStatus::Over
    } else {
        GameStatus::Running
    };

    let new_snake: Snake = move_snake(&state.snake, &new_head, &dir, ate_the_fruit);
    
    let new_fruit: Position = if ate_the_fruit {
        get_pos_from_seed(&state.step, &state.limit, &state.seed)
    } else { 
        state.fruit.clone() 
    };

    let new_points: i32 = if ate_the_fruit {
        &state.points + 1
    } else {
        state.points.clone()
    };

    let new_step: i32 = &state.step + 1;

    State {
        seed: state.seed.clone(),
        step: new_step,
        points: new_points,
        status: new_status,
        snake: new_snake,
        fruit: new_fruit,
        limit: state.limit.clone(),
    }
}
