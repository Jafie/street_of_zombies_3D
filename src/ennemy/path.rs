//! How the zombies find their way around the obstacles.
//!
//! The arena is cut into small squares. From the one of the player, the walking distance spreads to
//! all the others, once for the whole horde: each zombie then only goes down to its nearest
//! neighbour square. It is done again only when the player enters another square.

use bevy::prelude::*;

use crate::game::ARENA_HALF_SIZE;
use crate::physics::Obstacles;

const CELL_SIZE: f32 = 30.0;
/// Space the largest zombie needs on each side
const CLEARANCE: f32 = 27.0;
/// Space the smallest one needs
const SMALLEST_BODY: f32 = 16.0;
/// Distances between two squares, side by side and in diagonal. Whole numbers close to the real
/// ratio, which keeps the distances exact.
const STRAIGHT_COST: u32 = 10;
const DIAGONAL_COST: u32 = 14;
/// Cost of the squares nobody can reach
const UNREACHABLE: u32 = u32::MAX;
/// How much a zombie may rub against the obstacles on its way
const CONTACT_MARGIN: f32 = 0.5;
/// How many squares a zombie looks ahead, to cut the corners
const LOOK_AHEAD: usize = 8;
/// How far to look for a square large enough for any zombie, in squares
const SEARCH_RADIUS: i32 = 3;

const COLUMNS: i32 = (2.0 * ARENA_HALF_SIZE.x / CELL_SIZE) as i32 + 1;
const ROWS: i32 = (2.0 * ARENA_HALF_SIZE.y / CELL_SIZE) as i32 + 1;

/// The way to the player from anywhere in the arena
#[derive(Resource, Default)]
pub(super) struct Paths {
    /// The squares where any zombie fits
    is_walkable: Vec<bool>,
    /// Walking distance between each square and the goal
    costs: Vec<u32>,
    /// The square of the player when the distances were measured
    goal: Option<IVec2>,
}

impl Paths {
    pub(super) fn new(obstacles: &Obstacles) -> Self {
        let mut paths = Paths {
            is_walkable: (0..ROWS * COLUMNS)
                .map(|index| {
                    let cell = IVec2::new(index % COLUMNS, index / COLUMNS);
                    obstacles.is_free(center_of(cell), CLEARANCE)
                })
                .collect(),
            costs: Vec::new(),
            goal: None,
        };
        paths.close_pockets();
        paths
    }

    /// Only keep the largest area: the squares lost between the obstacles lead nowhere
    fn close_pockets(&mut self) {
        let mut largest_area = Vec::new();
        let mut is_seen = vec![false; self.is_walkable.len()];

        for index in 0..self.is_walkable.len() {
            if is_seen[index] || !self.is_walkable[index] {
                continue;
            }
            is_seen[index] = true;
            let mut area = vec![IVec2::new(index as i32 % COLUMNS, index as i32 / COLUMNS)];
            let mut next = 0;
            while let Some(cell) = area.get(next).copied() {
                next += 1;
                for neighbour in neighbours(cell, 1) {
                    if !is_seen[index_of(neighbour)] && self.is_step_possible(cell, neighbour) {
                        is_seen[index_of(neighbour)] = true;
                        area.push(neighbour);
                    }
                }
            }
            if area.len() > largest_area.len() {
                largest_area = area;
            }
        }

        self.is_walkable.fill(false);
        for cell in largest_area {
            self.is_walkable[index_of(cell)] = true;
        }
    }

    /// Where a zombie shall go now, to reach `to` in the end: straight to it when nothing is in the
    /// way
    ///
    /// # Arguments
    ///
    /// * `radius` - Space the zombie needs on each side
    /// * `reach` - Distance from the end at which the zombie stops
    pub(super) fn next_stop(
        &mut self,
        obstacles: &Obstacles,
        from: Vec2,
        to: Vec2,
        radius: f32,
        reach: f32,
    ) -> Vec2 {
        // A zombie sliding along a wall touches it, which does not mean the wall is in the way
        let radius = radius - CONTACT_MARGIN;
        let last_stop = to - (to - from).clamp_length_max(reach);
        if obstacles.is_way_free(from, last_stop, radius) {
            return to;
        }

        self.lead_to(obstacles, to);
        let Some(first_stop) = self.first_stop(obstacles, from, radius) else {
            // On the last square there is nothing closer: the player is right there
            return to;
        };
        let mut cell = first_stop;
        for _ in 0..LOOK_AHEAD {
            let further = self
                .closest_neighbour(cell)
                .filter(|next| obstacles.is_way_free(from, center_of(*next), radius));
            let Some(next_cell) = further else {
                break;
            };
            cell = next_cell;
        }

        center_of(cell)
    }

    /// The square a zombie shall walk to first: among those around it, the closest one to the goal it
    /// can go straight to. The zombie itself may be right against an obstacle, where no square is
    /// walkable.
    fn first_stop(&self, obstacles: &Obstacles, from: Vec2, radius: f32) -> Option<IVec2> {
        let start = cell_at(from);
        let mut around = [(UNREACHABLE, start); 9];
        for (place, cell) in around.iter_mut().zip(neighbours(start, 1).chain([start])) {
            *place = (self.cost(cell), cell);
        }
        around.sort_unstable_by_key(|(cost, _)| *cost);

        let is_goal = self.cost(start) == 0;
        around
            .into_iter()
            .filter(|(cost, _)| !is_goal && *cost < UNREACHABLE)
            .map(|(_, cell)| cell)
            .find(|cell| obstacles.is_way_free(from, center_of(*cell), radius))
            .or_else(|| self.way_out(obstacles, from, radius))
    }

    /// The nearest square a zombie can go straight to, when it is lost between the obstacles
    fn way_out(&self, obstacles: &Obstacles, from: Vec2, radius: f32) -> Option<IVec2> {
        let start = cell_at(from);
        if self.is_walkable(start) {
            return None;
        }

        neighbours(start, SEARCH_RADIUS)
            .filter(|cell| self.is_walkable(*cell))
            .filter(|cell| obstacles.is_way_free(from, center_of(*cell), radius))
            .min_by_key(|cell| {
                (
                    center_of(*cell).distance_squared(from) as u32,
                    cell.x,
                    cell.y,
                )
            })
    }

    /// Measure the distances to a new goal, unless it is in the same square as the last one
    fn lead_to(&mut self, obstacles: &Obstacles, goal: Vec2) {
        let goal_cell = cell_at(goal);
        if self.goal == Some(goal_cell) {
            return;
        }
        self.goal = Some(goal_cell);
        self.costs.clear();
        self.costs.resize(self.is_walkable.len(), UNREACHABLE);

        // The player can stand closer to a wall than the largest zombie
        let nearest_cell = |radius: f32| {
            neighbours(goal_cell, SEARCH_RADIUS)
                .chain([goal_cell])
                .filter(|cell| self.is_walkable(*cell))
                .filter(|cell| obstacles.is_way_free(goal, center_of(*cell), radius))
                .min_by(|a, b| {
                    let distance = |cell: &IVec2| center_of(*cell).distance_squared(goal);
                    distance(a).total_cmp(&distance(b))
                })
        };
        // From where a zombie can go straight to them, if possible
        let nearest_cell = nearest_cell(SMALLEST_BODY).or_else(|| nearest_cell(CELL_SIZE / 4.0));
        if let Some(cell) = nearest_cell {
            self.spread_from(cell);
        }
    }

    /// Dijkstra's algorithm. The squares waiting are sorted by distance in a ring of buckets, because
    /// they are never further than one step apart.
    fn spread_from(&mut self, start: IVec2) {
        const BUCKETS: usize = DIAGONAL_COST as usize + 1;
        let mut buckets: [Vec<IVec2>; BUCKETS] = Default::default();
        let mut waiting = 1;
        let mut cost = 0;
        self.costs[index_of(start)] = 0;
        buckets[0].push(start);

        while waiting > 0 {
            while let Some(cell) = buckets[cost as usize % BUCKETS].pop() {
                waiting -= 1;
                // Reached by a shorter way since it was put there
                if self.costs[index_of(cell)] != cost {
                    continue;
                }
                for neighbour in neighbours(cell, 1) {
                    if !self.is_step_possible(cell, neighbour) {
                        continue;
                    }
                    let is_diagonal = (neighbour - cell).element_product() != 0;
                    let step = if is_diagonal {
                        DIAGONAL_COST
                    } else {
                        STRAIGHT_COST
                    };
                    let neighbour_cost = &mut self.costs[index_of(neighbour)];
                    if cost + step < *neighbour_cost {
                        *neighbour_cost = cost + step;
                        buckets[(cost + step) as usize % BUCKETS].push(neighbour);
                        waiting += 1;
                    }
                }
            }
            cost += 1;
        }
    }

    /// The square next to this one from which the goal is the closest. `None` on the goal itself.
    fn closest_neighbour(&self, cell: IVec2) -> Option<IVec2> {
        neighbours(cell, 1)
            .filter(|neighbour| {
                // From next to a wall, any way out is fine
                !self.is_walkable(cell) || self.is_step_possible(cell, *neighbour)
            })
            .min_by_key(|neighbour| self.cost(*neighbour))
            .filter(|neighbour| self.cost(*neighbour) < self.cost(cell))
    }

    /// True when a zombie can go from a square to its neighbour, without cutting the corner of an
    /// obstacle
    fn is_step_possible(&self, from: IVec2, to: IVec2) -> bool {
        self.is_walkable(to)
            && self.is_walkable(IVec2::new(from.x, to.y))
            && self.is_walkable(IVec2::new(to.x, from.y))
    }

    fn is_walkable(&self, cell: IVec2) -> bool {
        is_inside(cell) && self.is_walkable[index_of(cell)]
    }

    fn cost(&self, cell: IVec2) -> u32 {
        self.costs
            .get(index_of(cell))
            .copied()
            .unwrap_or(UNREACHABLE)
    }
}

/// The squares around one, inside the arena
fn neighbours(cell: IVec2, radius: i32) -> impl Iterator<Item = IVec2> {
    (-radius..=radius)
        .flat_map(move |y| (-radius..=radius).map(move |x| IVec2::new(x, y)))
        .filter(|offset| *offset != IVec2::ZERO)
        .map(move |offset| cell + offset)
        .filter(|neighbour| is_inside(*neighbour))
}

fn is_inside(cell: IVec2) -> bool {
    (0..COLUMNS).contains(&cell.x) && (0..ROWS).contains(&cell.y)
}

fn index_of(cell: IVec2) -> usize {
    (cell.y * COLUMNS + cell.x) as usize
}

fn center_of(cell: IVec2) -> Vec2 {
    (cell.as_vec2() + 0.5) * CELL_SIZE - ARENA_HALF_SIZE
}

/// The square of a position inside the arena
fn cell_at(position: Vec2) -> IVec2 {
    ((position + ARENA_HALF_SIZE) / CELL_SIZE)
        .as_ivec2()
        .clamp(IVec2::ZERO, IVec2::new(COLUMNS - 1, ROWS - 1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::Obstacle;

    const RADIUS: f32 = 17.0;
    const REACH: f32 = 25.0;
    const STEP: f32 = 3.0;

    /// Walk from a position to another. The distance walked, or `None` when it never gets there.
    fn walk(obstacles: &Obstacles, from: Vec2, to: Vec2) -> Option<f32> {
        let mut paths = Paths::new(obstacles);
        let mut position = from;
        for step in 0..3000 {
            if position.distance(to) <= REACH {
                return Some(step as f32 * STEP);
            }
            let stop = paths.next_stop(obstacles, position, to, RADIUS, REACH);
            let direction = (stop - position).normalize();
            position = obstacles.push_out(position + direction * STEP, RADIUS);
        }
        None
    }

    #[test]
    fn way_is_straight_without_obstacle() {
        let obstacles = Obstacles::default();
        let mut paths = Paths::new(&obstacles);
        let (from, to) = (Vec2::new(-1000., 400.), Vec2::new(900., -700.));

        assert_eq!(paths.next_stop(&obstacles, from, to, RADIUS, REACH), to);
    }

    #[test]
    fn zombie_walks_around_a_wall() {
        let wall = Obstacle::block(Vec2::ZERO, Vec2::new(400., 20.), Vec2::X);
        let obstacles = Obstacles::new(&[wall]);

        let distance = walk(&obstacles, Vec2::new(0., 100.), Vec2::new(0., -100.)).unwrap();

        // The shortest way around, with some margin
        assert!((440. ..620.).contains(&distance), "walked {distance}");
    }

    #[test]
    fn zombie_gets_out_of_a_dead_end() {
        // A room open on the side opposite to the player
        let walls = [
            Obstacle::block(Vec2::new(0., -100.), Vec2::new(300., 20.), Vec2::X),
            Obstacle::block(Vec2::new(-150., 0.), Vec2::new(20., 220.), Vec2::X),
            Obstacle::block(Vec2::new(150., 0.), Vec2::new(20., 220.), Vec2::X),
        ];
        let obstacles = Obstacles::new(&walls);

        assert!(walk(&obstacles, Vec2::new(0., -60.), Vec2::new(0., -300.)).is_some());
    }

    #[test]
    fn zombie_reaches_a_player_with_their_back_to_a_wall() {
        let wall = Obstacle::block(Vec2::ZERO, Vec2::new(400., 14.), Vec2::X);
        let obstacles = Obstacles::new(&[wall]);
        let player = Vec2::new(13., -7. - RADIUS);

        assert!(walk(&obstacles, Vec2::new(20., 90.), player).is_some());
    }

    /// Wherever the player stands in the city, the zombies find them
    #[test]
    fn zombies_reach_every_corner_of_the_city() {
        let obstacles = crate::scenery::city_obstacles();
        let mut paths = Paths::new(&obstacles);
        let start = Vec2::new(0., -100.);
        // Some places all over the map, far from any pattern of the scenery
        let places: Vec<Vec2> = (0..1500)
            .map(|index| {
                let progress = Vec2::new(index as f32 * 0.7549, index as f32 * 0.5698).fract();
                (progress * 2. - 1.) * (ARENA_HALF_SIZE - 5.)
            })
            .filter(|place| obstacles.is_free(*place, RADIUS + 1.))
            .collect();
        assert!(places.len() > 1000);
        let mut unreachable = Vec::new();

        for place in places {
            // The way there, then the way back
            for (from, to) in [(start, place), (place, start)] {
                let mut position = from;
                let mut steps = 0;
                while position.distance(to) > REACH + 5. {
                    let stop = paths.next_stop(&obstacles, position, to, RADIUS, REACH);
                    let direction = (stop - position).normalize_or_zero();
                    position = obstacles.walk(position, position + direction * STEP, RADIUS);
                    steps += 1;
                    if steps == 1500 {
                        unreachable.push(format!("{from} to {to}, stuck at {position}"));
                        break;
                    }
                }
            }
        }
        assert!(unreachable.is_empty(), "{unreachable:#?}");
    }
}
