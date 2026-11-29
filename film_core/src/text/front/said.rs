//! A film's lines said: its head, each statement, the names given a value.

use super::*;

impl Lower<'_> {
    pub(super) fn file(&mut self, file: &File) {
        for stmt in &file.head {
            match &stmt.kind {
                Kind::Let { .. } | Kind::Set { .. } => {
                    let before = std::mem::take(&mut self.out);
                    self.stmt(stmt);
                    let made = std::mem::replace(&mut self.out, before);
                    self.pending.extend(made);
                }
                _ => self.stmt(stmt),
            }
            self.remember_comment(stmt);
        }
        for scene in &file.scenes {
            let number = self.number(scene.span);
            let args: Vec<String> = scene.args.iter().map(|arg| arg.text.clone()).collect();
            let shape = Shape::Opens { place: args.first().cloned().unwrap_or_default(), listed: args.iter().skip(1).cloned().collect() };
            self.made(number, format!("scene: {}", args.join(" ")), shape);
            let pending = std::mem::take(&mut self.pending);
            self.out.extend(pending);
            self.cast = args.iter().skip(1).map(|name| name.split(':').next().unwrap_or(name).to_string()).collect();
            self.scopes.push(HashMap::new());
            self.stmts(&scene.body);
            self.scopes.pop();
        }
    }

    pub(super) fn stmts(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            self.stmt(stmt);
            self.remember_comment(stmt);
        }
    }

    /// A comment kept for what follows it (a recipe's doc); any other line
    /// lets them go.
    pub(super) fn remember_comment(&mut self, stmt: &Stmt) {
        match &stmt.kind {
            Kind::Comment(comment) => self.comments.push(comment.trim().to_string()),
            _ => self.comments.clear(),
        }
    }

    /// The lines that stmts write, apart.
    pub(super) fn apart(&mut self, stmts: &[Stmt]) -> Vec<Out> {
        let before = std::mem::take(&mut self.out);
        self.scopes.push(HashMap::new());
        self.stmts(stmts);
        self.scopes.pop();
        std::mem::replace(&mut self.out, before)
    }

    pub(super) fn beside(stmt: &Stmt, line: String) -> String {
        match &stmt.beside {
            Some(beside) => match &beside.named {
                Some(name) => format!("{line} & as {}", name.text),
                None => format!("{line} &"),
            },
            None => line,
        }
    }

    /// A statement, its lines told as written on its own line.
    pub(super) fn stmt(&mut self, stmt: &Stmt) {
        let kept = std::mem::replace(&mut self.own, self.source.position(stmt.span.start).line);
        self.statement(stmt);
        self.own = kept;
    }

    fn statement(&mut self, stmt: &Stmt) {
        let number = self.number(stmt.span);
        match &stmt.kind {
            Kind::Blank => self.nothing(number, ""),
            Kind::Comment(comment) => self.nothing(number, format!("# {comment}")),
            Kind::Title(title) => self.made(number, format!("title: {title}"), Shape::Title(title.clone())),
            Kind::Moment(moment) => self.word(number, "moment", moment.split_whitespace().map(str::to_string).collect()),
            Kind::Uses(name) => self.word(number, "uses", vec![name.text.clone()]),
            Kind::Includes(name) => self.word(number, "include", vec![name.text.clone()]),
            Kind::For(target) => self.word(number, "for", target.text.split_whitespace().map(str::to_string).collect()),
            Kind::Naming { name, species } => self.naming(number, &name.text, &species.text),
            // (`transition: wipe`: how the next scene opens.)
            Kind::Said(said) if said.who.text == "transition" && said.manners.is_empty() => {
                self.made(number, format!("transition: {}", said.text), Shape::Transition(said.text.trim().to_string()));
            }
            // (Its who left out, in a `track`: the track's.)
            Kind::Said(said) if said.who.text.is_empty() => match self.track.clone() {
                Some(who) => {
                    let mut said = said.clone();
                    said.who.text = who;
                    let pieces = said.languages.iter().find(|other| other.code.text == self.language).map_or(&said.pieces, |other| &other.pieces).clone();
                    self.said_line(stmt, &said, &pieces, number, false);
                }
                None => self.error(stmt.span, "a line said starts with who says it (only a `track` leaves him out)"),
            },
            Kind::Said(said) => {
                // (In the language played, if the line gives it; else in English.)
                let chosen = &self.language;
                let pieces = said.languages.iter().find(|other| other.code.text == *chosen).map_or(&said.pieces, |other| &other.pieces).clone();
                self.said_line(stmt, said, &pieces, number, false);
            }
            // (In a `track who`: who first.)
            Kind::Call(call) if self.tracked(call).is_some() => {
                let who = self.tracked(call).unwrap_or_default();
                let mut args = vec![language::ast::Arg { span: call.word.span, text: call.word.text.clone(), kind: ArgKind::Word }];
                args.extend(call.args.iter().cloned());
                let call = language::ast::Call { word: language::ast::Name { text: who, span: call.word.span }, args };
                let stmt = Stmt { kind: Kind::Call(call), ..stmt.clone() };
                self.statement(&stmt);
            }
            // (`piplup lob new grenade at p`: one more of them made there, a
            // name of its own, as `let g = new grenade` makes it.)
            Kind::Call(call) if call.args.windows(2).any(|pair| pair[0].text == "new" && matches!(pair[1].kind, ArgKind::Word)) => {
                let mut args = Vec::new();
                let mut given = call.args.iter().peekable();
                while let Some(arg) = given.next() {
                    match given.peek() {
                        Some(next) if arg.text == "new" && matches!(next.kind, ArgKind::Word) => {
                            let thing = given.next().expect("peeked");
                            args.push(language::ast::Arg { text: self.made_new(&thing.text), span: arg.span.to(thing.span), kind: ArgKind::Word });
                        }
                        _ => args.push(arg.clone()),
                    }
                }
                let call = language::ast::Call { word: call.word.clone(), args };
                let stmt = Stmt { kind: Kind::Call(call), ..stmt.clone() };
                self.statement(&stmt);
            }
            Kind::Call(call) => {
                // (`cease sound rain`, `cease ambient wind`, `cease anim a`: a sound's, a word's.)
                let sound = call.args.first().is_some_and(|first| matches!(first.text.as_str(), "sound" | "ambient" | "anim"));
                if call.word.text == "cease" && !sound {
                    match call.args.as_slice() {
                        [name] => self.flow(number, crate::emit::cancel(crate::words::plain(&name.text))),
                        _ => self.error(stmt.span, "“cease” takes the name of a block (“every … as name”)"),
                    }
                    return;
                }
                // (`pikachu walk to right`: who first, then the word; read
                // as `walk pikachu to right`.)
                // (Someone kept by a name, known as it plays: who first too.)
                // (A name given someone here, `for each t in squad`: who first,
                // even named as a word, `t`, `face`.)
                let given = call.args.first().is_some_and(|second| self.put.contains_key(&call.word.text) && self.lexicon.is_word(&second.text, &self.text));
                let kept = !call.args.is_empty() && (self.kept_who(&call.word.text) || given);
                let subject =
                    self.fighting == 0 && (kept || self.lexicon.subject_first(&call.word.text, call.args.first().map(|arg| arg.text.as_str()), &self.text));
                let (mut line, rest) = match subject {
                    true => {
                        let who = language::ast::Arg { span: call.word.span, text: call.word.text.clone(), kind: ArgKind::Word };
                        (format!("{} {}", call.args[0].text, self.subject(&who, number)), &call.args[1..])
                    }
                    false => (call.word.text.clone(), &call.args[..]),
                };
                for arg in rest {
                    line.push(' ');
                    line.push_str(&self.arg(arg, number));
                }
                let line = Self::beside(stmt, line);
                // (Someone known as it plays: the line for whichever he is.)
                if let Some(line) = self.switched(number, line) {
                    self.line_word(number, line);
                }
            }
            // (`let g = new grenade`: one more of them, a name of its own
            // (`grenade101`, a call's `grenade3001`), which `g` stands for.)
            Kind::Let { kept: false, name, value: Expr { kind: ExprKind::New(thing), .. } } => {
                let made = self.made_new(&thing.text);
                self.put.insert(name.text.clone(), made);
            }
            // (`let plan = [target: meowth, shots: 3]`: each field a value of
            // its own, read as `plan.target`, `plan.shots`.)
            Kind::Let { kept: false, name, value: Expr { kind: ExprKind::Record(fields), .. } } => {
                for (field, value) in fields {
                    let key = format!("{}.{}", name.text, field.text);
                    // (Someone of the scene: the field names him.)
                    if let ExprKind::Name(who) = &value.kind
                        && self.variable(who).is_none()
                        && !matches!(who.as_str(), "true" | "false")
                    {
                        let who = self.put.get(who).cloned().unwrap_or_else(|| who.clone());
                        self.put.insert(key, who);
                        continue;
                    }
                    let one = Stmt {
                        kind: Kind::Let { kept: false, name: language::ast::Name { text: key, span: field.span }, value: value.clone() },
                        ..stmt.clone()
                    };
                    self.statement(&one);
                }
            }
            Kind::Let { kept, name, value } => {
                let var = if *kept {
                    name.text.clone()
                } else if let Some(call) = &self.call {
                    format!("_{}_{}", crate::words::plain(&name.text).replace(".", "_"), call.id)
                } else {
                    format!("_{}", name.text.replace(".", "_"))
                };
                if let Some(scope) = self.scopes.last_mut() {
                    scope.insert(name.text.clone(), var.clone());
                }
                // (`keep`: the game's, given to the film; its value only when the game gives none.)
                if *kept {
                    let none = engine::Condition { var: var.clone(), compare: engine::Compare::Equal, value: engine::Value::Number(0.0) };
                    self.flow(number, FlowBeat::If(engine::Test { any: vec![vec![none]] }));
                    self.assign(&var, value, number);
                    self.flow(number, FlowBeat::EndIf);
                } else {
                    self.assign(&var, value, number);
                }
            }
            Kind::Set { name, value } => match (self.variable(&name.text), &value.kind) {
                (Some(var), _) => self.assign(&var, value, number),
                // (`buddy = who`, `hero = pikachu`, anywhere: a name given
                // someone of the cast, not a number.)
                (None, ExprKind::Name(species)) if self.variable(species).is_none() => self.naming(number, &name.text, species),
                (None, _) => self.error(name.span, format!("“{}” has no value: “let {} = …” first", name.text, name.text)),
            },
            Kind::Return(value) => {
                let Some(recipe) = self.recipe.as_ref().map(|recipe| recipe.name.clone()) else {
                    self.error(stmt.span, "“return” only makes sense in a recipe");
                    return;
                };
                // (This call's own: copied to the recipe's as the call ends, `recipes`.)
                if let Some(value) = value {
                    let own = self.call.as_ref().map_or_else(|| format!("_return_{recipe}"), |call| format!("_return_{}", call.id));
                    self.assign(&own, value, number);
                }
                // (Before its end: the rest of the recipe left, to its end's mark,
                // one of this call's own.)
                if let Some(within) = self.recipe.as_mut().filter(|within| within.last != Some(stmt.span.start)) {
                    within.early = true;
                    let id = self.call.as_ref().map_or(0, |call| call.id);
                    self.flow(number, crate::emit::goto(format!("_returned_{id}")));
                }
            }
            Kind::Break => self.flow(number, FlowBeat::Break),
            Kind::Continue => self.flow(number, FlowBeat::Continue),
            Kind::Block(block) => self.block(stmt, block, number),
            Kind::Stop(_) | Kind::Until { .. } | Kind::Within { .. } => self.v3_stmt(stmt, number),
            Kind::Unreadable(_) => {}
        }
    }

    /// A line said, its pieces as written in the language played: words
    /// chosen by a test (`{if met: Hi | Hello}`) make it two lines, the one
    /// whose test holds said as the film plays.
    fn said_line(&mut self, stmt: &Stmt, said: &language::ast::Said, pieces: &[Piece], number: usize, chosen: bool) {
        if let Some(at) = pieces.iter().position(|piece| matches!(piece, Piece::Choose { .. })) {
            let Piece::Choose { test, then, otherwise } = &pieces[at] else { return };
            let Some(test) = self.test(test, number) else { return };
            let with = |chosen: &[Piece]| pieces[..at].iter().chain(chosen).chain(&pieces[at + 1..]).cloned().collect::<Vec<Piece>>();
            let (then, otherwise) = (with(then), with(otherwise));
            self.flow(number, FlowBeat::If(test));
            self.said_line(stmt, said, &then, number, true);
            self.flow(number, FlowBeat::Else);
            self.said_line(stmt, said, &otherwise, number, true);
            self.flow(number, FlowBeat::EndIf);
            return;
        }
        let who = self.put.get(&said.who.text).cloned().unwrap_or_else(|| said.who.text.clone());
        let mut text = String::new();
        for piece in pieces {
            match piece {
                Piece::Text(plain) => text.push_str(plain),
                Piece::Pause(pause) => text.push_str(&format!("[{}]", pause.written())),
                Piece::Value(value) => text.push_str(&self.filled(value, number)),
                Piece::Choose { .. } => {}
            }
        }
        // (Words chosen left out leave no two spaces.)
        let text = if chosen { text.split(' ').filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" ") } else { text };
        // (`narrate: Long ago...`: no one's line, the narrator's word.)
        if who == "narrate" && said.manners.is_empty() {
            let words: Vec<String> = text.split_whitespace().map(str::to_string).collect();
            self.made(number, format!("narrate {text}"), Shape::Word { verb: who, words, wait: true });
            return;
        }
        let manners: Vec<&str> = said.manners.iter().map(|manner| manner.text.as_str()).collect();
        let brackets = (!manners.is_empty()).then(|| manners.join(", "));
        let head = match &brackets {
            Some(brackets) => format!("{who} ({brackets})"),
            None => who.clone(),
        };
        let line = if text.is_empty() { format!("{head}:") } else { format!("{head}: {text}") };
        let line = Self::beside(stmt, line);
        // (Beside the film unnamed: `&`; named, `& as name` stays
        // among its words, read by the said line.)
        let beside = stmt.beside.as_ref().is_some_and(|beside| beside.named.is_none());
        let words = if beside { text.trim().to_string() } else { line[line.find(':').map_or(0, |colon| colon + 1)..].trim().to_string() };
        self.made(number, line, Shape::Said { who, brackets, words, beside });
    }

    /// Where a name's value is kept, if a line gave it one.
    /// `hero = pikachu`, `buddy = who` in a recipe: a name given someone,
    /// what the call gave put in.
    fn naming(&mut self, number: usize, name: &str, species: &str) {
        let species = self.given_word(species);
        let shape = Shape::Naming { name: name.to_string(), species: species.clone() };
        self.made(number, format!("{name} = {species}"), shape);
    }

    pub(super) fn variable(&self, name: &str) -> Option<String> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name).cloned())
    }

    pub(super) fn assign(&mut self, var: &str, value: &Expr, number: usize) {
        // (A value of the v3's, past a number: a point, someone, a team, an event…)
        if self.assign_live(var, value, number) || self.assign_event(var, value, number) {
            return;
        }
        if let ExprKind::Text(text) = &value.kind {
            self.flow(number, DataBeat::SetText { var: var.to_string(), text: text.replace(char::is_whitespace, "_") });
            return;
        }
        if let Some(field) = self.value(value, number) {
            self.flow(number, crate::emit::set(var, operand(&field)));
        }
    }
}

impl Lower<'_> {
    /// One more thing of that kind (`new grenade`): a name of its own,
    /// `grenade101`, a call's `grenade3001`.
    pub(super) fn made_new(&mut self, thing: &str) -> String {
        self.news += 1;
        let base = self.call.as_ref().map_or(100, |call| call.id * 1000);
        format!("{}{}", crate::words::plain(thing), base + self.news)
    }
}
