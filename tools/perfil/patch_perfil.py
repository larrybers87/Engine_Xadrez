import pathlib
import sys

root = pathlib.Path(sys.argv[1]) / "engine" / "src"


def edit(name, fn):
    p = root / name
    t = p.read_text(encoding="utf-8")
    t2 = fn(t)
    assert t2 != t, name
    p.write_text(t2, encoding="utf-8")


# --- prof.rs: contabilidade EXCLUSIVA por categoria, com rdtsc -----------------------------
(root / "prof.rs").write_text(
    """
//! Contadores de ciclos por categoria (instrumentação TEMPORÁRIA, só na cópia de perfil).
use core::arch::x86_64::_rdtsc;
pub const REST: usize = 0;
pub const GEN: usize = 1;
pub const MAKE: usize = 2; // make_move + unmake_move
pub const ATTACKED: usize = 3; // is_attacked (legalidade e xeque)
pub const EVAL: usize = 4;
pub const ORDER: usize = 5; // MovePicker, filtro e ordenação MVV-LVA da quiescência
pub const DRAW: usize = 6; // repetição/50 lances/material
pub const N: usize = 7;
pub const NAMES: [&str; N] = ["resto(busca,Game,laços)", "geração pseudo-legal", "make/unmake", "is_attacked", "avaliação", "ordenação (picker/MVV-LVA)", "checagem de empate"];
pub static mut ACC: [u64; N] = [0; N];
pub static mut CALLS: [u64; N] = [0; N];
static mut CUR: usize = 0;
static mut T0: u64 = 0;
pub struct Guard(usize);
#[inline(always)]
pub fn enter(cat: usize) -> Guard {
    unsafe {
        let now = _rdtsc();
        ACC[CUR] += now - T0;
        let prev = CUR;
        CUR = cat;
        T0 = now;
        CALLS[cat] += 1;
        Guard(prev)
    }
}
impl Drop for Guard {
    #[inline(always)]
    fn drop(&mut self) {
        unsafe {
            let now = _rdtsc();
            ACC[CUR] += now - T0;
            CUR = self.0;
            T0 = now;
        }
    }
}
pub fn reset() {
    unsafe {
        ACC = [0; N];
        CALLS = [0; N];
        CUR = 0;
        T0 = _rdtsc();
    }
}
pub fn snapshot() -> ([u64; N], [u64; N]) {
    unsafe {
        let now = _rdtsc();
        ACC[CUR] += now - T0;
        T0 = now;
        (ACC, CALLS)
    }
}
""",
    encoding="utf-8",
)

edit("lib.rs", lambda t: t.replace("pub mod perft;", "pub mod perft;\npub mod prof;"))


def board(t):
    t = t.replace("pub fn is_attacked(&self,", "pub fn is_attacked_inner(&self,")
    t = t.replace("pub fn make_move(&mut self,", "pub fn make_move_inner(&mut self,")
    t = t.replace("pub fn unmake_move(&mut self,", "pub fn unmake_move_inner(&mut self,")
    t += """
impl Board {
    #[inline]
    pub fn is_attacked(&self, sq: u8, by: Color) -> bool {
        let _g = crate::prof::enter(crate::prof::ATTACKED);
        self.is_attacked_inner(sq, by)
    }
    #[inline]
    pub fn make_move(&mut self, m: Move) -> Undo {
        let _g = crate::prof::enter(crate::prof::MAKE);
        self.make_move_inner(m)
    }
    #[inline]
    pub fn unmake_move(&mut self, m: Move, undo: Undo) {
        let _g = crate::prof::enter(crate::prof::MAKE);
        self.unmake_move_inner(m, undo)
    }
}
"""
    return t


edit("board.rs", board)


def movegen(t):
    t = t.replace(
        "pub fn pseudo_legal_moves(&self, list: &mut MoveList)",
        "pub fn pseudo_legal_moves_inner(&self, list: &mut MoveList)",
    )
    t += """
impl Board {
    pub fn pseudo_legal_moves(&self, list: &mut MoveList) {
        let _g = crate::prof::enter(crate::prof::GEN);
        self.pseudo_legal_moves_inner(list)
    }
}
"""
    return t


edit("movegen.rs", movegen)

edit(
    "eval.rs",
    lambda t: t.replace(
        "pub fn evaluate_white(board: &Board) -> i32 {",
        "pub fn evaluate_white(board: &Board) -> i32 {\n    let _g = crate::prof::enter(crate::prof::EVAL);\n    evaluate_white_inner(board)\n}\nfn evaluate_white_inner(board: &Board) -> i32 {",
    ),
)


def search(t):
    t = t.replace(
        "fn draw_score(game: &mut Game) -> Option<i32> {",
        "fn draw_score(game: &mut Game) -> Option<i32> {\n    let _g = crate::prof::enter(crate::prof::DRAW);\n    draw_score_inner(game)\n}\nfn draw_score_inner(game: &mut Game) -> Option<i32> {",
    )
    t = t.replace(
        "fn tactical_moves(board: &Board) -> MoveList {",
        "fn tactical_moves(board: &Board) -> MoveList {\n    let _g = crate::prof::enter(crate::prof::ORDER);\n    tactical_moves_inner(board)\n}\nfn tactical_moves_inner(board: &Board) -> MoveList {",
    )
    t = t.replace(
        "    fn new(board: &Board, moves: MoveList, first: Option<Move>) -> MovePicker {",
        "    fn new(board: &Board, moves: MoveList, first: Option<Move>) -> MovePicker {\n        let _g = crate::prof::enter(crate::prof::ORDER);",
    )
    t = t.replace(
        "    fn next(&mut self) -> Option<Move> {\n        let n = self.moves.len();",
        "    fn next(&mut self) -> Option<Move> {\n        let _g = crate::prof::enter(crate::prof::ORDER);\n        let n = self.moves.len();",
    )
    return t


edit("search.rs", search)
