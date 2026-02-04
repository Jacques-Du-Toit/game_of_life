use minifb::{Key, Window, WindowOptions};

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
    let mut cells: Vec<u32> = vec![BLACK_PIXEL; (HEIGHT / CELL_SIZE) * cells_per_row];
    cells[30] = WHITE_PIXEL;
    cells[281] = WHITE_PIXEL;
    cells[100] = WHITE_PIXEL;

    let mut buffer: Vec<u32> = vec![BLACK_PIXEL; WIDTH * HEIGHT];

    let mut window = initialise_window(15);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
        cells_to_buffer(&cells, &mut buffer, cells_per_row);
        cells = time_step(&cells, cells_per_row);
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

fn time_step(cells: &Vec<u32>, cells_per_row: usize) -> Vec<u32> {
    let mut new_cells: Vec<u32> = Vec::new();
    for (i, cell) in cells.iter().enumerate() {
        let (left, right, up, down) = get_neighbour_indexes(i, cells_per_row, cells.len());
        let (left, right, up, down) = (cells[left], cells[right], cells[up], cells[down]);
        let new_val = match (*cell, left, right, up, down) {
            (BLACK_PIXEL, BLACK_PIXEL, BLACK_PIXEL, BLACK_PIXEL, BLACK_PIXEL) => BLACK_PIXEL,
            (BLACK_PIXEL, BLACK_PIXEL, BLACK_PIXEL, BLACK_PIXEL, WHITE_PIXEL) => WHITE_PIXEL,
            (BLACK_PIXEL, BLACK_PIXEL, BLACK_PIXEL, WHITE_PIXEL, BLACK_PIXEL) => WHITE_PIXEL,
            (BLACK_PIXEL, BLACK_PIXEL, WHITE_PIXEL, BLACK_PIXEL, BLACK_PIXEL) => WHITE_PIXEL,
            (BLACK_PIXEL, WHITE_PIXEL, BLACK_PIXEL, BLACK_PIXEL, BLACK_PIXEL) => WHITE_PIXEL,
            (BLACK_PIXEL, BLACK_PIXEL, BLACK_PIXEL, WHITE_PIXEL, WHITE_PIXEL) => BLACK_PIXEL,
            (BLACK_PIXEL, BLACK_PIXEL, WHITE_PIXEL, BLACK_PIXEL, WHITE_PIXEL) => BLACK_PIXEL,
            (BLACK_PIXEL, WHITE_PIXEL, BLACK_PIXEL, BLACK_PIXEL, WHITE_PIXEL) => BLACK_PIXEL,
            (BLACK_PIXEL, BLACK_PIXEL, WHITE_PIXEL, WHITE_PIXEL, BLACK_PIXEL) => BLACK_PIXEL,
            (BLACK_PIXEL, WHITE_PIXEL, BLACK_PIXEL, WHITE_PIXEL, BLACK_PIXEL) => BLACK_PIXEL,
            (BLACK_PIXEL, WHITE_PIXEL, WHITE_PIXEL, BLACK_PIXEL, BLACK_PIXEL) => BLACK_PIXEL,
            (BLACK_PIXEL, BLACK_PIXEL, WHITE_PIXEL, WHITE_PIXEL, WHITE_PIXEL) => BLACK_PIXEL,
            (BLACK_PIXEL, WHITE_PIXEL, BLACK_PIXEL, WHITE_PIXEL, WHITE_PIXEL) => BLACK_PIXEL,
            (BLACK_PIXEL, WHITE_PIXEL, WHITE_PIXEL, BLACK_PIXEL, WHITE_PIXEL) => BLACK_PIXEL,
            (BLACK_PIXEL, WHITE_PIXEL, WHITE_PIXEL, WHITE_PIXEL, BLACK_PIXEL) => BLACK_PIXEL,
            (BLACK_PIXEL, WHITE_PIXEL, WHITE_PIXEL, WHITE_PIXEL, WHITE_PIXEL) => WHITE_PIXEL,

            (WHITE_PIXEL, BLACK_PIXEL, BLACK_PIXEL, BLACK_PIXEL, BLACK_PIXEL) => WHITE_PIXEL,
            (WHITE_PIXEL, BLACK_PIXEL, BLACK_PIXEL, BLACK_PIXEL, WHITE_PIXEL) => WHITE_PIXEL,
            (WHITE_PIXEL, BLACK_PIXEL, BLACK_PIXEL, WHITE_PIXEL, BLACK_PIXEL) => WHITE_PIXEL,
            (WHITE_PIXEL, BLACK_PIXEL, WHITE_PIXEL, BLACK_PIXEL, BLACK_PIXEL) => WHITE_PIXEL,
            (WHITE_PIXEL, WHITE_PIXEL, BLACK_PIXEL, BLACK_PIXEL, BLACK_PIXEL) => WHITE_PIXEL,
            (WHITE_PIXEL, BLACK_PIXEL, BLACK_PIXEL, WHITE_PIXEL, WHITE_PIXEL) => BLACK_PIXEL,
            (WHITE_PIXEL, BLACK_PIXEL, WHITE_PIXEL, BLACK_PIXEL, WHITE_PIXEL) => BLACK_PIXEL,
            (WHITE_PIXEL, WHITE_PIXEL, BLACK_PIXEL, BLACK_PIXEL, WHITE_PIXEL) => BLACK_PIXEL,
            (WHITE_PIXEL, BLACK_PIXEL, WHITE_PIXEL, WHITE_PIXEL, BLACK_PIXEL) => BLACK_PIXEL,
            (WHITE_PIXEL, WHITE_PIXEL, BLACK_PIXEL, WHITE_PIXEL, BLACK_PIXEL) => BLACK_PIXEL,
            (WHITE_PIXEL, WHITE_PIXEL, WHITE_PIXEL, BLACK_PIXEL, BLACK_PIXEL) => WHITE_PIXEL,
            (WHITE_PIXEL, BLACK_PIXEL, WHITE_PIXEL, WHITE_PIXEL, WHITE_PIXEL) => BLACK_PIXEL,
            (WHITE_PIXEL, WHITE_PIXEL, BLACK_PIXEL, WHITE_PIXEL, WHITE_PIXEL) => BLACK_PIXEL,
            (WHITE_PIXEL, WHITE_PIXEL, WHITE_PIXEL, BLACK_PIXEL, WHITE_PIXEL) => BLACK_PIXEL,
            (WHITE_PIXEL, WHITE_PIXEL, WHITE_PIXEL, WHITE_PIXEL, BLACK_PIXEL) => BLACK_PIXEL,
            (WHITE_PIXEL, WHITE_PIXEL, WHITE_PIXEL, WHITE_PIXEL, WHITE_PIXEL) => WHITE_PIXEL,
            (_, _, _, _, _) => 0x0000FF,
        };
        new_cells.push(new_val);
    }
    new_cells
}

fn get_neighbour_indexes(
    i: usize,
    cells_per_row: usize,
    len_cells: usize,
) -> (usize, usize, usize, usize) {
    let left_right = i % cells_per_row;
    let left = match left_right {
        0 => i + cells_per_row - 1, // is the leftmost cell so to the left is rightmost cell
        _ => i - 1,
    };
    let right = match left_right {
        x if x == cells_per_row - 1 => i + 1 - cells_per_row, // is the rightmost cell so to the right is leftmost cell
        _ => i + 1,
    };
    let up: usize;
    if i >= cells_per_row {
        up = i - cells_per_row;
    } else {
        up = len_cells - cells_per_row + i;
    };
    let down: usize;
    if i + cells_per_row < len_cells {
        down = i + cells_per_row;
    } else {
        down = i % cells_per_row;
    };
    (left, right, up, down)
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
