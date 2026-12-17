use os::*;

// Rosetta Code: Kosaraju
const N: usize = 8;

struct Graph {
    adj: [[u16; 3]; N],
    len: [u16; N],
}

struct State {
    seen: [bool; N],
    order: [u16; N],
    count: usize,
    root: [u16; N],
}

fn visit(g: &Graph, s: &mut State, u: usize) {
    if !s.seen[u] {
        s.seen[u] = true;
        for i in 0..g.len[u] as usize {
            visit(g, s, g.adj[u][i] as usize);
        }
        s.order[s.count] = u as u16;
        s.count += 1;
    }
}

fn assign(g: &Graph, s: &mut State, u: usize, root: u16) {
    if s.root[u] == 0xFFFF {
        s.root[u] = root;
        for v in 0..N {
            for i in 0..g.len[v] as usize {
                if g.adj[v][i] as usize == u {
                    assign(g, s, v, root);
                }
            }
        }
    }
}

fn main() {
    let g = Graph {
        adj: [[1, 0, 0], [2, 0, 0], [0, 0, 0], [1, 2, 4], [3, 5, 0], [2, 6, 0], [5, 0, 0], [4, 6, 7]],
        len: [1, 1, 1, 3, 2, 2, 1, 3],
    };
    let mut s = State { seen: [false; N], order: [0; N], count: 0, root: [0xFFFF; N] };
    for u in 0..N {
        visit(&g, &mut s, u);
    }
    let mut i = N;
    while i > 0 {
        i -= 1;
        let u = s.order[i];
        assign(&g, &mut s, u as usize, u);
    }
    for u in 0..N {
        number(s.root[u]);
        put(' ');
    }
    put('\n');
}
