pub fn unified(current: &str, desired: &str) -> String {
    if current == desired {
        return String::new();
    }
    let current_lines: Vec<&str> = current.lines().collect();
    let desired_lines: Vec<&str> = desired.lines().collect();
    if current_lines.len() > 400 || desired_lines.len() > 400 {
        return format!(
            "@@ {} lignes actuelles, {} lignes dans le profil\n",
            current_lines.len(),
            desired_lines.len()
        );
    }
    let mut table = vec![vec![0u16; desired_lines.len() + 1]; current_lines.len() + 1];
    for i in (0..current_lines.len()).rev() {
        for j in (0..desired_lines.len()).rev() {
            table[i][j] = if current_lines[i] == desired_lines[j] {
                table[i + 1][j + 1].saturating_add(1)
            } else {
                table[i + 1][j].max(table[i][j + 1])
            };
        }
    }
    let mut out = String::from("--- actuel\n+++ profil\n");
    let mut i = 0;
    let mut j = 0;
    let mut emitted = 0usize;
    while i < current_lines.len() && j < desired_lines.len() {
        if emitted == 80 {
            out.push_str("@@ diff tronqué\n");
            return out;
        }
        if current_lines[i] == desired_lines[j] {
            out.push(' ');
            out.push_str(current_lines[i]);
            out.push('\n');
            i += 1;
            j += 1;
        } else if table[i + 1][j] >= table[i][j + 1] {
            out.push('-');
            out.push_str(current_lines[i]);
            out.push('\n');
            i += 1;
        } else {
            out.push('+');
            out.push_str(desired_lines[j]);
            out.push('\n');
            j += 1;
        }
        emitted += 1;
    }
    while i < current_lines.len() && emitted < 80 {
        out.push('-');
        out.push_str(current_lines[i]);
        out.push('\n');
        i += 1;
        emitted += 1;
    }
    while j < desired_lines.len() && emitted < 80 {
        out.push('+');
        out.push_str(desired_lines[j]);
        out.push('\n');
        j += 1;
        emitted += 1;
    }
    if i < current_lines.len() || j < desired_lines.len() {
        out.push_str("@@ diff tronqué\n");
    }
    out
}
