use std::collections::HashSet;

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
   visited: &mut HashSet<(usize, usize)>,
) -> bool {
   // stop if wall or visited
   if maze[row][col] == '#' || visited.contains(&(row, col)) {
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
         maze[row][col] = '.';
   }

   let directions = [(1, 0), (0, 1), (-1, 0), (0, -1)];

   for (dr, dc) in directions.iter() {
         let new_row = row as isize + dr;
         let new_col = col as isize + dc;

         // Check boundaries and if the cell is not a wall and not visited
         if new_row >= 0
            && new_row < maze.len() as isize
            && new_col >= 0
            && new_col < maze[0].len() as isize
           
         {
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

   // Backtrack unmark the path
   if maze[row][col] != 'S' {
         maze[row][col] = ' ';
   }

   false
}

// Function to print the maze
fn print_maze(maze: &Vec<Vec<char>>) {
   for row in maze {
         for &cell in row {
               print!("{} ", cell);
         }
         println!();
   }
}