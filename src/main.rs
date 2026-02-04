use minifb::{Key, Window, WindowOptions};
use rand::Rng;

const WIDTH: usize = 2500;
const HEIGHT: usize = 1500;
const CELL_SIZE: usize = 10;
const BLACK_PIXEL: u32 = 0;
const WHITE_PIXEL: u32 = 0xFFFFFF;

struct Cells {
    contents: Vec<u32>,
    cells_per_row: usize,
    pointer: usize,
}

impl Cells {
    fn get(&self) -> u32 {
        self.contents[self.pointer]
    }

    fn set(&mut self, val: u32) {
        self.contents[self.pointer] = val;
    }

    fn alive(&self) -> bool {
        self.get() == WHITE_PIXEL
    }

    fn left(&mut self) -> &mut Self {
        self.pointer = match self.pointer % self.cells_per_row {
            0 => self.pointer + self.cells_per_row - 1,
            _ => self.pointer - 1,
        };
        self
    }

    fn right(&mut self) -> &mut Self {
        self.pointer = match self.pointer % self.cells_per_row {
            x if x == self.cells_per_row - 1 => self.pointer + 1 - self.cells_per_row,
            _ => self.pointer + 1,
        };
        self
    }

    fn up(&mut self) -> &mut Self {
        if self.pointer >= self.cells_per_row {
            self.pointer = self.pointer - self.cells_per_row;
        } else {
            self.pointer = self.contents.len() - self.cells_per_row + self.pointer;
        };
        self
    }

    fn down(&mut self) -> &mut Self {
        if self.pointer + self.cells_per_row < self.contents.len() {
            self.pointer = self.pointer + self.cells_per_row;
        } else {
            self.pointer = self.pointer % self.cells_per_row;
        };
        self
    }
}

fn main() {
    let cells_per_row = WIDTH / CELL_SIZE;
    // even though these are fixed size - the amount of data is too large for the stack
    let mut cell_contents = vec![BLACK_PIXEL; (HEIGHT / CELL_SIZE) * cells_per_row];

    for _ in 0..6000 {
        let rand_index: usize = rand::rng().random_range(0..cell_contents.len());
        cell_contents[rand_index] = WHITE_PIXEL;
    }

    let mut cells = Cells {
        contents: cell_contents,
        cells_per_row: cells_per_row,
        pointer: 0,
    };

    cells.set(WHITE_PIXEL);
    cells.down().set(WHITE_PIXEL);
    cells.right().set(WHITE_PIXEL);
    cells.pointer = 0;

    let mut buffer: Vec<u32> = vec![BLACK_PIXEL; WIDTH * HEIGHT];

    let mut window = initialise_window(15);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
        cells_to_buffer(&cells.contents, &mut buffer, cells_per_row);
        cells = time_step(cells);
    }
}

fn initialise_window(target_fps: usize) -> Window {
    let mut window = Window::new(
        "Draw a Box - ESC to exit",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )
    .unwrap_or_else(|e| {
        panic!("{}", e);
    });
    window.set_target_fps(target_fps);

    window
}

fn cell_index_to_buffer_index(
    cell_index: usize,
    cell_size: usize,
    cells_per_row: usize,
    buffer_width: usize,
) -> usize {
    ((cell_index / cells_per_row) * buffer_width + cell_index % cells_per_row) * cell_size
}

fn cells_to_buffer(cells: &Vec<u32>, buffer: &mut Vec<u32>, cells_per_row: usize) {
    for (i, cell) in cells.iter().enumerate() {
        // probably be more efficient if we cut out the middle man and just went from index to index
        let mut buffer_index = cell_index_to_buffer_index(i, CELL_SIZE, cells_per_row, WIDTH);
        for _ in 1..CELL_SIZE {
            for _ in 1..CELL_SIZE {
                if let Some(pixel) = buffer.get_mut(buffer_index) {
                    *pixel = *cell;
                } else {
                    println!("Tried to draw outside the screen at index {}", buffer_index);
                }
                buffer_index += 1;
            }
            buffer_index -= CELL_SIZE - 1;
            buffer_index += WIDTH;
        }
    }
}

fn count_neighbours(cells: &mut Cells) -> u8 {
    let mut count = 0;
    #[rustfmt::skip]
    {
        if cells.up().alive() { count += 1 };
        if cells.right().alive() { count += 1 };
        if cells.down().alive() { count += 1 };
        if cells.down().alive() { count += 1 };
        if cells.left().alive() { count += 1 };
        if cells.left().alive() { count += 1 };
        if cells.up().alive() { count += 1 };
        if cells.up().alive() { count += 1 };
    };
    cells.right().down(); // re-position
    count
}

fn time_step(mut cells: Cells) -> Cells {
    let mut new_cell_contents: Vec<u32> = vec![];

    cells.pointer = 0;
    for _ in 1..=cells.contents.len() {
        let num_neighbours = count_neighbours(&mut cells);
        let new_cell = match num_neighbours {
            2 => cells.get(), // remains the same
            3 => WHITE_PIXEL, // birth or survive
            _ => BLACK_PIXEL, // death
        };
        new_cell_contents.push(new_cell);
        cells.pointer += 1;
    }
    Cells {
        contents: new_cell_contents,
        cells_per_row: cells.cells_per_row,
        pointer: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*; // Import functions from the main code

    #[test]
    fn test_index_translation() {
        // 1. Define "Truth Table"
        let test_cases = vec![
            (0, 3, 4, 12, 0),
            (1, 3, 4, 12, 3),
            (2, 3, 4, 12, 6),
            (3, 3, 4, 12, 9),
            (4, 3, 4, 12, 36),
            (5, 3, 4, 12, 39),
            (11, 3, 4, 12, 81),
        ];

        // 2. Loop through them
        for (cell_index, cell_size, row_width, buffer_width, expected_buffer_index) in test_cases {
            let real_buffer_index =
                cell_index_to_buffer_index(cell_index, cell_size, row_width, buffer_width);

            // 3. Custom assertion message so you know WHICH case failed
            assert_eq!(
                real_buffer_index,
                expected_buffer_index,
                "Failed with inputs {:?}",
                (
                    cell_index,
                    cell_size,
                    row_width,
                    buffer_width,
                    expected_buffer_index,
                    real_buffer_index
                )
            );
        }
    }

    #[test]
    fn test_cell_struct() {
        #[rustfmt::skip]
        let mut contents = vec![
            BLACK_PIXEL, BLACK_PIXEL, BLACK_PIXEL, WHITE_PIXEL,
            WHITE_PIXEL, WHITE_PIXEL, BLACK_PIXEL, BLACK_PIXEL,
        ];
        let mut cells = Cells {
            contents: contents,
            cells_per_row: 4,
            pointer: 0,
        };
        assert_eq!(cells.pointer, 0);
        assert_eq!(cells.get(), BLACK_PIXEL);

        cells.left();
        assert_eq!(cells.pointer, 3);
        assert_eq!(cells.get(), WHITE_PIXEL);

        assert_eq!(cells.down().left().pointer, 6);
        assert_eq!(cells.down().left().get(), BLACK_PIXEL);
    }
}
