use indexmap::IndexMap; // ts keeps the order of insertion

#[derive(Debug)]
pub struct Field {
    pub pos: usize,
    pub idx: usize
}

#[derive(Debug)]
pub struct Template {
    pub ground: String,
    pub fields: Vec<Field>,
    pub field_types_count: usize
}

#[derive(Eq, PartialEq, Debug)]
enum ParseFieldState {
    Begin,
    Identifier,
    End
}

#[derive(Eq, PartialEq, Debug)]
pub enum ParseErrorType {
    UnclosedField,
    UnexpectedCharacter,
    ExpectedIdentifier,
    ExpectedCloseSymbol,
    EncodingError
}

#[derive(Clone, Copy, Debug)]
pub struct TextLoc {
    pub row: usize,
    pub column: usize,
}

#[derive(Debug)]
pub struct ParseError {
    index: usize,
    loc: TextLoc,
    err_type: ParseErrorType
}

#[derive(Debug)]
pub enum BuildErrorType {
    TooFewFills(usize, usize)
}

fn parse_field_id_as_bytes<'a>(s: &'a [u8], current_text_loc: &mut TextLoc) -> Result<(&'a str, usize), ParseError> {
    let mut i: usize = 0;
    let mut stage: ParseFieldState = ParseFieldState::Begin;
    let mut id_begin: usize = 0;

    let mut out: &[u8] = s;

    while i < s.len() {
        let c = s[i];

        if c == b'\n' {
            current_text_loc.row += 1;
            current_text_loc.column = 1;
        } else if c == b'\r' {
            current_text_loc.column = 1;
        } else {
            current_text_loc.column += 1;
        }

        if i == s.len() - 1 {
            if c == b'$' {
                match stage {
                    ParseFieldState::Begin => {
                        return Err( ParseError { index: i, loc: *current_text_loc, err_type: ParseErrorType::ExpectedIdentifier });
                    }
                    ParseFieldState::Identifier => {
                        stage = ParseFieldState::End;
                        out = &s[id_begin..i];
                        i+=1;
                        break;
                    }
                    ParseFieldState::End => {
                        i+=1;
                        break;
                    }
                }
            } else {
                return Err( ParseError { index: i, loc: *current_text_loc, err_type: ParseErrorType::UnclosedField });
            }
        }

        match c {
            b' ' | b'\r' | b'\n' | b'\t' => {
                match stage {
                    ParseFieldState::Begin | ParseFieldState::End => {},
                    ParseFieldState::Identifier => {
                        stage = ParseFieldState::End;
                        out = &s[id_begin..i];
                    }
                }
            },
            b'$' => {
                match stage {
                    ParseFieldState::Begin => {
                        return Err( ParseError { index: i, loc: *current_text_loc, err_type: ParseErrorType::ExpectedIdentifier });
                    }
                    ParseFieldState::Identifier => {
                        stage = ParseFieldState::End;
                        out = &s[id_begin..i];
                        i+=1;
                        break;
                    }
                    ParseFieldState::End => {
                        i+=1;
                        break;
                    }
                }
            },
            _ => {
                if (c >= b'A' && c <= b'Z')
                || (c >= b'a' && c <= b'z')
                || (c >= b'0' && c <= b'9')
                || c == b'_' {
                    match stage {
                        ParseFieldState::Begin => {
                            id_begin = i;
                            stage = ParseFieldState::Identifier;
                        },
                        ParseFieldState::Identifier => {},
                        ParseFieldState::End => {
                            return Err(ParseError {
                                    err_type: ParseErrorType::UnexpectedCharacter,
                                    loc: *current_text_loc,
                                    index: i
                                }
                            );
                        }
                    }
                } else {
                    return Err(ParseError { index: i, loc: *current_text_loc, err_type: ParseErrorType::UnexpectedCharacter })
                }
            }
        }
        i+=1;
    }

    let c = s[i];
    if c == b'\n' {
            current_text_loc.row += 1;
            current_text_loc.column = 0;
        } else if c == b'\r' {
            current_text_loc.column = 0;
        } else {
            current_text_loc.column += 1;
        }

    if c != b'>' {
        return Err(ParseError { index: i, loc: *current_text_loc, err_type: ParseErrorType::ExpectedCloseSymbol });
    }

    let out = std::str::from_utf8(out)
        .map_err(|_| ParseError {
            err_type: ParseErrorType::EncodingError,
            index: i + 1,
            loc: *current_text_loc
        })?;

    Ok((out, i + 1))
}

fn parse_field_id<'a>(s: &'a String, begin: usize, current_text_loc: &mut TextLoc) -> Result<(&'a str, usize), ParseError> {
    let mut i: usize = begin;
    let mut stage: ParseFieldState = ParseFieldState::Begin;
    let mut id_begin: usize = 0;

    let mut out: &str = s.as_str();
    //let mut c = s.chars().nth(begin).unwrap(); // TODO: handle error
    let len = s.chars().count();

    while i < len {
        let c = s.chars().nth(i);
        let c = match c {
            Some(c) => c,
            None => {
                return Err( ParseError { index: i, loc: *current_text_loc, err_type: ParseErrorType::UnclosedField });
            }
        };

        if c == '\n' {
            current_text_loc.row += 1;
            current_text_loc.column = 1;
        } else if c == '\r' {
            current_text_loc.column = 1;
        } else {
            current_text_loc.column += 1;
        }

        if i == len - 1 {
            if c == '$' {
                match stage {
                    ParseFieldState::Begin => {
                        return Err( ParseError { index: i, loc: *current_text_loc, err_type: ParseErrorType::ExpectedIdentifier });
                    }
                    ParseFieldState::Identifier => {
                        stage = ParseFieldState::End;
                        
                        let start_char = id_begin;
                        let end_char = i;
                        let mut indices = s.char_indices().map(|(i, _)| i);
                        let start = indices.nth(start_char).unwrap();
                        let end = indices.nth(end_char - start_char - 1).unwrap_or(s.len());

                        out = &s[start..end];

                        i+=1;
                        break;
                    }
                    ParseFieldState::End => {
                        i+=1;
                        break;
                    }
                }
            } else {
                return Err( ParseError { index: i, loc: *current_text_loc, err_type: ParseErrorType::UnclosedField });
            }
        }

        match c {
            ' ' | '\r' | '\n' | '\t' => {
                match stage {
                    ParseFieldState::Begin | ParseFieldState::End => {},
                    ParseFieldState::Identifier => {
                        stage = ParseFieldState::End;

                        let start_char = id_begin;
                        let end_char = i;
                        let mut indices = s.char_indices().map(|(i, _)| i);
                        let start = indices.nth(start_char).unwrap();
                        let end = indices.nth(end_char - start_char - 1).unwrap_or(s.len());

                        out = &s[start..end];
                    }
                }
            },
            '$' => {
                match stage {
                    ParseFieldState::Begin => {
                        return Err( ParseError { index: i, loc: *current_text_loc, err_type: ParseErrorType::ExpectedIdentifier });
                    }
                    ParseFieldState::Identifier => {
                        stage = ParseFieldState::End;

                        let start_char = id_begin;
                        let end_char = i;
                        let mut indices = s.char_indices().map(|(i, _)| i);
                        let start = indices.nth(start_char).unwrap();
                        let end = indices.nth(end_char - start_char - 1).unwrap_or(s.len());

                        out = &s[start..end];
                        i+=1;
                        break;
                    }
                    ParseFieldState::End => {
                        i+=1;
                        break;
                    }
                }
            },
            _ => {
                if (c >= 'A' && c <= 'Z')
                || (c >= 'a' && c <= 'z')
                || (c >= '0' && c <= '9')
                || c == '_' {
                    match stage {
                        ParseFieldState::Begin => {
                            id_begin = i;
                            stage = ParseFieldState::Identifier;
                        },
                        ParseFieldState::Identifier => {},
                        ParseFieldState::End => {
                            return Err(ParseError {
                                    err_type: ParseErrorType::UnexpectedCharacter,
                                    loc: *current_text_loc,
                                    index: i
                                }
                            );
                        }
                    }
                } else {
                    return Err(ParseError { index: i, loc: *current_text_loc, err_type: ParseErrorType::UnexpectedCharacter })
                }
            }
        }
        i+=1;
    }

    let c = s.chars().nth(i);
    let c = match c {
        Some(c) => c,
        None => { return Err(ParseError { index: i, loc: *current_text_loc, err_type: ParseErrorType::ExpectedCloseSymbol }); }
    };

    if c == '\n' {
            current_text_loc.row += 1;
            current_text_loc.column = 0;
        } else if c == '\r' {
            current_text_loc.column = 0;
        } else {
            current_text_loc.column += 1;
        }

    if c != '>' {
        return Err(ParseError { index: i, loc: *current_text_loc, err_type: ParseErrorType::ExpectedCloseSymbol });
    }

    Ok((out, i + 1))
}

// parses template as bytes, but breaks utf-8 encoding
pub fn parse_template_as_bytes(content: &String, max_len: usize) -> Result<Template, ParseError> {
    let mut out: Template = Template {
        ground: String::with_capacity(content.len()),
        fields: Vec::new(),
        field_types_count: 0
    };

    let mut current_text_loc = TextLoc { row: 1, column: 1 };

    let s = content.as_bytes();
    let mut i: usize = 0;

    let mut fields_map: IndexMap<&str, ()> = IndexMap::new();
    let mut fields_vec: Vec<Field> = Vec::new();

    let mut diff: usize = 0;
    while i < content.len() && i < max_len {
        let c = s[i];

        if c == b'\n' {
            current_text_loc.row += 1;
            current_text_loc.column = 1;
        } else if c == b'\r' {
            current_text_loc.column = 1;
        } else {
            current_text_loc.column += 1;
        }
        
        if i < content.len() - 1 && c == b'<' && s[i + 1] == b'$' {
            i+=1;

            let field_id = parse_field_id_as_bytes(&s[i + 1..], &mut current_text_loc);
            let field_id = match field_id {
                Ok(f) => f,
                Err(e) => {
                    return Err( ParseError { index: i + e.index, loc: e.loc, err_type: e.err_type })
                }
            };

            fields_map.entry(field_id.0).or_default();
            let fm_index = fields_map.get_index_of(field_id.0).unwrap(); // unwrap cause, it's guaranteed to exist (prev stmt)
            fields_vec.push(Field { pos: i - 1 - diff, idx: fm_index });

            diff += 2 + field_id.1;
            i += field_id.1;
        } else {
            // pushing parts of utf-8 bytes as entire utf-8 string chars can break utf-8 encoding
            out.ground.push(c as char);
        }

        i+=1;
    }

    for f in &fields_vec {
        println!("{} => {}", f.idx, f.pos);
    }

    out.fields = fields_vec;
    out.field_types_count = fields_map.len();

    Ok(out)
}

pub fn parse_template(content: &String, max_len: usize) -> Result<Template, ParseError> {
    let mut out: Template = Template {
        ground: String::with_capacity(content.len()),
        fields: Vec::new(),
        field_types_count: 0
    };

    let mut current_text_loc = TextLoc { row: 1, column: 1 };
    let mut i: usize = 0;

    let mut fields_map: IndexMap<&str, ()> = IndexMap::new();
    let mut fields_vec: Vec<Field> = Vec::new();

    let mut diff: usize = 0;
    let len = content.chars().count();
    let len = if max_len < len { max_len } else { len };

    while i < len {
        let c = content.chars().nth(i);
        let c = match c {
            Some(c) => c,
            None => {break;}
        };

        if c == '\n' {
            current_text_loc.row += 1;
            current_text_loc.column = 1;
        } else if c == '\r' {
            current_text_loc.column = 1;
        } else {
            current_text_loc.column += 1;
        }
        
        let next_c = match content.chars().nth(i + 1) {
            Some(c) => c,
            None => '\0'
        };

        if i < len - 1 && c == '<' && next_c == '$' {
            i+=1;

            let field_id = parse_field_id(&content, i + 1, &mut current_text_loc);
            let field_id = match field_id {
                Ok(f) => f,
                Err(e) => {
                    return Err( ParseError { index: e.index, loc: e.loc, err_type: e.err_type })
                }
            };

            fields_map.entry(field_id.0).or_default();
            let fm_index = fields_map.get_index_of(field_id.0).unwrap(); // unwrap cause, it's guaranteed to exist (prev stmt)
            fields_vec.push(Field { pos: i - 1 - diff, idx: fm_index });

            diff += field_id.1 - i + 2 - 1;
            i = field_id.1 - 1;
        } else {
            out.ground.push(c);
        }

        i+=1;
    }

    for f in &fields_vec {
        println!("{} => {}", f.idx, f.pos);
    }

    out.fields = fields_vec;
    out.field_types_count = fields_map.len();

    Ok(out)
}

impl Template {
    pub fn build_with_fill_reserve(&self, fills: &Vec<&str>, fill_reserve: usize) -> Result<String, BuildErrorType> {
        if fills.len() < self.field_types_count {
            return Err(BuildErrorType::TooFewFills(fills.len(), self.field_types_count));
        }
        
        let mut out: String = String::with_capacity(self.ground.len() + (self.fields.len() * fill_reserve));
        let mut used_fills_count: usize = 0;

        for (i, c) in self.ground.chars().enumerate() {
            while used_fills_count < self.fields.len() {
                let f = &self.fields[used_fills_count];
                if f.pos != i {
                    break;
                }
                out.push_str(fills[f.idx]);
                used_fills_count+=1;
            }
            out.push(c);
        }

        Ok(out)
    }
}