#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;
use alloc::vec;
use microbit::hal::gpio::Level;
use cortex_m_rt::entry;
use panic_halt as _;

static NUM_PIXELS: u16 = 241;
static WIDTH: u8 = 21;
static HEIGHT: u8 = 11;
static HEAD_COLOR: Color = Color {
    red: 0,
    green: 255,
    blue: 0,
};
static BODY_COLOR: Color = Color {
    red: 30,
    green: 255,
    blue: 30,
};

#[derive(Clone, Copy)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}

struct Snake {
    head: [u8; 2],
    direction: Direction,
    body: Vec<Direction>,
}

impl Direction {
    fn get_vector(&self) -> [i8; 2] {
        match self {
            Self::Up => [0, 1],
            Self::Right => [1, 0],
            Self::Down => [0, -1],
            Self::Left => [-1, 0],
        }
    }
}

impl core::default::Default for Snake {
    fn default() -> Self {
        Self {
            head: [10, 7],
            direction: Direction::Up,
            body: vec![Direction::Down, Direction::Down, Direction::Down],
        }
    }
}

impl Snake {
    fn start(&mut self, screen: &mut Screen) {
        // Set the pixel for the head to &HEAD_COLOR
        screen.set_pixel(self.head[0], self.head[1], &HEAD_COLOR);

        // Turn the rest of the pixels in the snake on
        let (mut position, body) = (self.head, self.body);

        for direction in self.body {
            let vector = direction.get_vector();
            position[0] = (position[0] as i8 + vector[0]).abs() as u8;
            position[1] = (position[1] as i8 + vector[1]).abs() as u8;

            screen.set_pixel(position[0], position[1], &BODY_COLOR);
        }

        screen.show();
    }
}

#[entry]
fn main() -> ! {
    {
        use core::mem::MaybeUninit;
        const HEAP_SIZE: usize = 4 * 1024;
        static mut HEAP_MEM: [MaybeUninit<u8>; HEAP_SIZE] = [MaybeUninit::uninit(); HEAP_SIZE];
        unsafe { HEAP.init(HEAP_MEM.as_ptr() as usize, HEAP_SIZE) }
    }

    if let Some(board) = microbit::Board::take() {
        let neopixel_strip = Neopixel::new(board.edge.e00.into_push_pull_output(Level::Low).into(), NUM_PIXELS);

        let mut screen = Screen::new(neopixel_strip, WIDTH, HEIGHT);

        let mut snake = Snake::default();

        snake.start(&mut screen);
    }

    panic!("End!")
}
