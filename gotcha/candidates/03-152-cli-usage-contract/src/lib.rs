use std::collections::HashMap;
use std::fmt::Write;

pub struct Flag<'a> {
    pub name: &'a str,
    pub required: bool,
    pub default: Option<&'a str>,
    pub exclusive: Option<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError<'a> {
    Unknown(&'a str),
    Duplicate(&'a str),
    Conflict { earlier: &'a str, later: &'a str },
    Missing(&'a str),
}

pub fn parse<'a>(
    flags: &[Flag<'a>],
    provided: &[(&'a str, &'a str)],
) -> Result<Vec<Option<&'a str>>, ParseError<'a>> {
    let indices: HashMap<_, _> = flags
        .iter()
        .enumerate()
        .map(|(i, flag)| (flag.name, i))
        .collect();
    let mut values = vec![None; flags.len()];
    let mut active_groups = HashMap::new();

    for &(name, value) in provided {
        let Some(&index) = indices.get(name) else {
            return Err(ParseError::Unknown(name));
        };
        if values[index].is_some() {
            return Err(ParseError::Duplicate(name));
        }
        if let Some(group) = flags[index].exclusive {
            if let Some(&earlier) = active_groups.get(&group) {
                return Err(ParseError::Conflict {
                    earlier,
                    later: name,
                });
            }
            active_groups.insert(group, name);
        }
        values[index] = Some(value);
    }

    for (flag, value) in flags.iter().zip(&mut values) {
        if value.is_none()
            && !flag
                .exclusive
                .is_some_and(|group| active_groups.contains_key(&group))
        {
            *value = flag.default;
        }
        if flag.required && value.is_none() {
            return Err(ParseError::Missing(flag.name));
        }
    }
    Ok(values)
}

pub fn usage(flags: &[Flag<'_>]) -> String {
    let mut output = String::new();
    for (index, flag) in flags.iter().enumerate() {
        if index > 0 {
            output.push(' ');
        }
        if flag.required && flag.default.is_none() {
            write!(&mut output, "--{} <VALUE>", flag.name).unwrap();
        } else {
            write!(&mut output, "[--{} <VALUE>]", flag.name).unwrap();
        }
    }
    output
}
