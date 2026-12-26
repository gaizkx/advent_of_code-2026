use std::{ops::Add, str::FromStr};

#[derive(Debug, PartialEq)]
pub enum FAButton {
    AddNumber(usize),
    MultiplyBy(usize),
    DivideBy(usize),
    ReplaceBy(usize, usize),
    ToOctal,
    BackSpace,
}

impl FAButton {
    pub fn press(&self, current: usize, limit_display_size: bool) -> usize {
        let result = match self {
            FAButton::AddNumber(n) => {
                let n = n.to_string();
                let display = current.to_string().add(&n);

                display.parse().unwrap()
            }
            FAButton::MultiplyBy(n) => current * n,
            FAButton::DivideBy(n) => current / n,
            FAButton::ReplaceBy(a, b) => {
                let a = a.to_string();
                let b = b.to_string();
                let display = current.to_string().replace(&a, &b);

                display.parse().unwrap()
            }
            FAButton::ToOctal => format!("{current:o}").parse().unwrap(),
            FAButton::BackSpace => current / 10,
        };

        if limit_display_size && result > 9999 {
            current
        } else {
            result
        }
    }
}

impl FromStr for FAButton {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let value = value.trim_prefix('[').trim_suffix(']');

        if value == "oct" {
            return Ok(FAButton::ToOctal);
        }

        if value == "bksp" {
            return Ok(FAButton::BackSpace);
        }

        if let Some(stripped) = value.strip_prefix('*') {
            return stripped
                .parse::<usize>()
                .map(FAButton::MultiplyBy)
                .map_err(|_| ());
        }

        if let Some(stripped) = value.strip_prefix('/') {
            return stripped
                .parse::<usize>()
                .map(FAButton::DivideBy)
                .map_err(|_| ());
        }

        if value.contains("->") {
            let Some(parts) = value
                .split("->")
                .map(|s| s.parse().ok())
                .collect::<Option<Vec<usize>>>()
            else {
                return Err(());
            };

            if parts.len() != 2 {
                return Err(());
            }

            return Ok(FAButton::ReplaceBy(parts[0], parts[1]));
        }

        value
            .parse::<usize>()
            .map(FAButton::AddNumber)
            .map_err(|_| ())
    }
}
