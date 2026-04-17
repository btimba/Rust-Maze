use std::collections::HashSet;
use std::{thread, time};

fn main() {
   let mut maze = vec![
         vec!['S', ' ', ' ', '#',' ', ' '],
         vec!['#', '#', ' ', '#',' ', ' '],
         vec![' ', ' ', ' ', '#',' ', ' '],
         vec![' ', '#', '#', '#',' ', ' '],
         vec![' ', ' ', ' ', ' ',' ', 'E'],
   ];

   let start = find_position(&maze, 'S').expect("Start position not found");
   let mut visited = HashSet::new();

   println!("Original Maze:");
   print_maze(&maze);

   if solve_maze(&mut maze, start.0, start.1, &mut visited) {
         println!("Maze solved:");
         print_maze(&maze);
      } else {
         println!("No path found.");
   }   
}

fn find_position(maze: &Vec<Vec<char>>, target: char) -> Option<(usize, usize)> {
   for (row_index, row) in maze.iter().enumerate() {
         for (col_index, &cell) in row.iter().enumerate() {
               if cell == target {
                     return Some((row_index, col_index));
               }
         }
   }None
}

// Recursive function to solve the maze
fn solve_maze(
   maze: &mut Vec<Vec<char>>,
   row: usize,
   col: usize,
   visited: &mut std::collections::HashSet<(usize, usize)>,
) -> bool {
   // stop if wall or visited
   if row >= maze.len() || col >= maze[0].len() 
   || maze[row][col] == '#' 
   || visited.contains(&(row, col)) 
   {
      return false;
   }

   // Found the end
   if maze[row][col] == 'E' {
      return true;
   }

   // Mark visited
   visited.insert((row, col));

   //Mark the path
   if maze[row][col] != 'S' {
      maze[row][col] = '*';
   }

   //animation step
   print!("\x1B[2J\x1B[1;1H"); // Clear screen
   print_maze(maze);

   thread::sleep(time::Duration::from_millis(200)); // Pause for animation

   let directions = [(1, 0), (0, 1), (-1, 0), (0, -1)];

   for (dr, dc) in directions{
         let new_row = row as isize + dr;
         let new_col = col as isize + dc;

         // Check boundaries and if the cell is not a wall and not visited
         if new_row >= 0 && new_col >= 0 {

            if solve_maze
            (maze, 
            new_row as usize,
            new_col as usize,
            visited,
            ) {
                  return true;
            }
      }
   }

   // Backtrack unmark the path also for animation
   if maze[row][col] != 'S' {
      maze[row][col] = ' ';
   }

   print!("\x1B[2J\x1B[1;1H"); // Clear screen
   print_maze(maze);

      thread::sleep(time::Duration::from_millis(200)); // Pause for animation

   false
}

// Function to print the maze
fn print_maze(maze: &Vec<Vec<char>>) {
   for row in maze {
         for &cell in row {
            match cell {
                  'S' => print!("\x1B[32m{}\x1B[0m ", cell), // Green for Start
                  'E' => print!("\x1B[31m{}\x1B[0m ", cell), // Red for End
                  '#' => print!("\x1B[90m{}\x1B[0m ", cell), // Gray for Walls
                  '*' => print!("\x1B[34m{}\x1B[0m ", cell), // Blue for Path
                  _ => print!("{} ", cell), // Default for open paths
            }
              
         }
         println!();
   }
}