use crate::display::{DISPLAY_HEIGHT, DISPLAY_WIDTH};
use bevy::prelude::*;
use embedded_graphics::{pixelcolor::Rgb565, prelude::*};
use esp_hal::rng::Rng;

// Based on https://github.com/georgik/esp32-conways-game-of-life-rs/blob/main/esp32-s3-lcd-ev-board-embassy/src/main.rs
#[derive(Resource)]
pub struct Grid {
    rng: Rng,
    grid: [[u8; Self::GRID_WIDTH]; Self::GRID_HEIGHT],
}

impl Default for Grid {
    fn default() -> Self {
        Self {
            rng: Rng::new(),
            grid: [[0u8; _]; _],
        }
    }
}
impl Grid {
    const CELL_SIZE: u8 = 5;
    const GRID_WIDTH: usize = (DISPLAY_WIDTH / Self::CELL_SIZE as u16) as usize;
    const GRID_HEIGHT: usize = (DISPLAY_HEIGHT / Self::CELL_SIZE as u16) as usize;

    #[rustfmt::skip]
    const NEIGHBORS: [(i8, i8); 8] = [
        (-1, -1), (0, -1), (1, -1),
        (-1,  0),          (1,  0),
        (-1,  1), (0,  1), (1,  1)
    ];

    pub fn new() -> Self {
        Self::default()
    }

    pub fn randomize(&mut self) {
        self.grid.iter_mut().for_each(|row| {
            self.rng.read(row);
            row.iter_mut()
                .for_each(|cell| *cell = if *cell & 1 != 0 { 1 } else { 0 });
        });
    }

    pub fn handle_touch(&mut self, point: (u32, u32)) {
        let cell = (
            point.0 / Self::CELL_SIZE as u32,
            point.1 / Self::CELL_SIZE as u32,
        );
        self.grid[cell.1 as usize][cell.0 as usize] = 1;
    }

    pub fn update(&mut self) {
        let mut new_grid = [[0u8; Self::GRID_WIDTH]; Self::GRID_HEIGHT];
        #[allow(clippy::needless_range_loop)]
        for y in 0..Self::GRID_HEIGHT {
            for x in 0..Self::GRID_WIDTH {
                // Count neighbors: consider a cell alive if its age is >0.
                let mut alive_neighbors = 0;
                Self::NEIGHBORS.iter().for_each(|&(i, j)| {
                    let nx = ((x as isize + i as isize + Self::GRID_WIDTH as isize)
                        % Self::GRID_WIDTH as isize) as usize;
                    let ny = ((y as isize + j as isize + Self::GRID_HEIGHT as isize)
                        % Self::GRID_HEIGHT as isize) as usize;
                    if self.grid[ny][nx] > 0 {
                        alive_neighbors += 1;
                    }
                });
                if self.grid[y][x] > 0 {
                    // Live cell survives if 2 or 3 neighbors; increment age.
                    if alive_neighbors == 2 || alive_neighbors == 3 {
                        new_grid[y][x] = self.grid[y][x].saturating_add(1);
                    } else {
                        new_grid[y][x] = 0;
                    }
                } else {
                    // Dead cell becomes alive if exactly 3 neighbors.
                    if alive_neighbors == 3 {
                        new_grid[y][x] = 1;
                    } else {
                        new_grid[y][x] = 0;
                    }
                }
            }
        }
        self.grid = new_grid;
    }

    /// Maps cell age (1..=max_age) to a color. Newborn cells are dark blue and older cells become brighter (toward white).
    fn age_to_color(age: u8) -> Rgb565 {
        if age == 0 {
            Rgb565::BLACK
        } else {
            let max_age = 10;
            let a = age.min(max_age) as u32; // clamp age and use u32 for intermediate math
            let r = ((31 * a) + 5) / max_age as u32;
            let g = ((63 * a) + 5) / max_age as u32;
            let b = 31; // Keep blue channel constant
            // Convert back to u8 and return the color.
            Rgb565::new(r as u8, g as u8, b)
        }
    }

    /// Draws the game grid using the cell age for color.
    pub fn render<D: DrawTarget<Color = Rgb565>>(&self, display: &mut D) -> Result<(), D::Error> {
        let border_color = Rgb565::new(230, 230, 230);
        let pixels = self.grid.iter().flat_map(|row| {
            (0..Self::CELL_SIZE).flat_map(|y| {
                row.iter().flat_map(move |&age| {
                    if age > 0 {
                        if y == 0 || y == Self::CELL_SIZE - 1 {
                            [border_color; Self::CELL_SIZE as usize]
                        } else {
                            let color = Self::age_to_color(age);
                            let mut cell = [color; Self::CELL_SIZE as usize];
                            cell[0] = border_color;
                            cell[Self::CELL_SIZE as usize - 1] = border_color;
                            cell
                        }
                    } else {
                        [Rgb565::BLACK; Self::CELL_SIZE as usize]
                    }
                })
            })
        });
        display.fill_contiguous(&display.bounding_box(), pixels)
    }
}
