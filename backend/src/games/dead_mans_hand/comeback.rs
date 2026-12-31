// Coming back from the dead: the table average so far
use super::DeadMansHand;
use super::state::Chips;

impl DeadMansHand {
    // Every chip on the table, stacks and pot, shared between the seated players, broke ones
    // too. Rounded down to a whole number of big blinds
    pub(super) fn table_average(&self) -> Chips {
        let seats = self.table.seats();
        let Ok(seated) = Chips::try_from(seats.len()) else {
            return 0;
        };
        if seated == 0 {
            return 0;
        }
        let stacks: Chips = seats.iter().map(|seat| seat.stack()).sum();
        let average = (stacks + self.table.pot()) / seated;
        let big = self.blinds.big.max(1);
        average - average % big
    }
}
