use crate::queries::{QUERIES, Rel};
use cp_core::search::fold;

pub struct Doc {
    pub text: String,
    pub folded: String,
    pub planted: bool,
}

pub struct Corpus {
    pub docs: Vec<Doc>,
    pub relevant: Vec<Vec<usize>>,
    pub rejected: usize,
}

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    pub fn pick<'a, T>(&mut self, from: &'a [T]) -> &'a T {
        &from[self.below(from.len())]
    }

    fn zipf(&mut self, n: usize) -> usize {
        let u = (self.next() >> 11) as f64 / (1u64 << 53) as f64;
        let rank = ((n as f64 + 1.0).powf(u) - 1.0).floor() as usize;
        rank.min(n - 1)
    }
}

pub fn words_of(folded: &str) -> Vec<&str> {
    folded
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect()
}

pub fn holds(rel: &Rel, folded: &str, words: &[&str]) -> bool {
    match rel {
        Rel::Sub(any) => any.iter().any(|s| folded.contains(&fold(s))),
        Rel::Pre(any) => any
            .iter()
            .any(|p| words.iter().any(|w| w.starts_with(&fold(p)))),
        Rel::Word(any) => any.iter().any(|p| words.contains(&fold(p).as_str())),
        Rel::All(all) => all.iter().all(|r| holds(r, folded, words)),
    }
}

const EN: [&str; 24] = [
    "We are meeting on Thursday in the Ventura room.",
    "If anyone cannot make it, let us know before Wednesday.",
    "Remember to renew the certificate before October.",
    "The blob quota gets swept while the machine is idle.",
    "Order delivery on March twelve, two parcels, no signature.",
    "The kernel freeze moves to next week.",
    "Lunch is on the third floor today.",
    "The weekly sync is moved to the morning.",
    "Please bring your laptop and charger.",
    "The printer on the second floor is out of toner.",
    "Thanks for the quick reply yesterday.",
    "The build took nine minutes on the old runner.",
    "Our new office opens in spring.",
    "The team picked the blue theme for the slides.",
    "Coffee machine is fixed, enjoy.",
    "Please review the draft before noon.",
    "Holiday schedule is posted in the hall.",
    "Parking is free after six in the evening.",
    "The keynote runs for forty minutes.",
    "Remember to water the plants on Monday.",
    "We moved the release to the end of the month.",
    "The survey closes on Sunday night.",
    "Bring a jacket, it gets cold by the lake.",
    "The tickets were booked for the morning train.",
];

const ES: [&str; 20] = [
    "Nos juntamos el jueves en la sala grande.",
    "Si alguien no puede venir, avise antes del miércoles.",
    "El almuerzo es en el tercer piso.",
    "La reunión semanal se movió a la mañana.",
    "Traigan el computador y el cargador.",
    "Gracias por la respuesta rápida de ayer.",
    "El horario de vacaciones está en el pasillo.",
    "El estacionamiento es gratis después de las seis.",
    "Recuerden regar las plantas el lunes.",
    "Movimos el lanzamiento al fin de mes.",
    "La encuesta cierra el domingo en la noche.",
    "Lleven chaqueta, hace frío junto al lago.",
    "Los pasajes son para el tren de la mañana.",
    "El café de la esquina abre temprano.",
    "La entrega llega en dos cajas sin firma.",
    "Revisa el borrador antes del mediodía.",
    "El equipo eligió el tema azul.",
    "La oficina nueva abre en primavera.",
    "El servidor se reinicia los domingos.",
    "Hoy hay feria en la plaza.",
];

const ZH: [&str; 14] = [
    "今天天气很好，我们去公园散步吧。",
    "请在周五之前提交报告。",
    "这个周末我要去北京看朋友。",
    "会议改到下午三点。",
    "他每天早上喝一杯咖啡。",
    "我们的团队正在测试新版本。",
    "请把这个文件发给经理。",
    "明天早上八点出发。",
    "火车票已经买好了。",
    "这家餐厅的面条很好吃。",
    "孩子们在操场上玩。",
    "图书馆周一不开门。",
    "我忘了带钥匙。",
    "价格比去年高了一点。",
];

const JA: [&str; 12] = [
    "会議は午後三時からです。",
    "このファイルを送ってください。",
    "明日の朝、駅で会いましょう。",
    "新しいバージョンをテストしています。",
    "昼ごはんは三階の食堂です。",
    "週末は友達と映画を見ました。",
    "電車が少し遅れています。",
    "資料を印刷しておきます。",
    "お疲れさまでした。",
    "駐車場は六時から無料です。",
    "コーヒーを一杯ください。",
    "大阪は曇りのち晴れでしょう。",
];

const KO: [&str; 10] = [
    "내일 아침에 역에서 만나요.",
    "새 버전을 테스트하고 있습니다.",
    "점심은 삼층 식당에서 먹어요.",
    "주말에 친구와 영화를 봤어요.",
    "기차가 조금 늦어지고 있습니다.",
    "자료를 인쇄해 두겠습니다.",
    "수고하셨습니다.",
    "주차장은 여섯 시부터 무료입니다.",
    "커피 한 잔 주세요.",
    "서울은 흐리고 비가 오겠습니다.",
];

const HAN: &str = "的一是不了人我在有他这中大来上国个到说们为子和你地出道也时年得就那要下以生会自着去之过家学对可她里后小么心多天而能好都然没日于起还发成事只作当想看文无开手十用主行方又如前所本见经头面公同三已老从动两长知民样现分将外但身些与高意进把法此实回二理美点月明其种声全工己话儿者向情部正名定女问力机给等几很业最间新什打便位因重被走电四第门相次东政海口使教西再平真听世气信北少关并内加化由却代军产入先山五太水万市眼体别处总才场师书比住员九笑性通目华报立马命张活难神数件安表原车白应路期叫死常提感金何更反合放做系计或司利受光王果亲界及今京务制解各任至清物台象记边共风战干接它许八特觉望直服毛林题建南度统色字请交爱让认算论百吃义科怎元社术结六功指思非流每青管夫连远资队跟带花快条院变联言权往展该领传近留红治决周保达办运武半候七必城父强步完革深区即求品士转量空甚众技轻程告江语英基派满式李息写呢识极令黄德收脸钱党倒未持取设始版双历越史商千片容研像找友孩站广改议形委早房音火际则首单据导影失拿网香似斯专石若兵弟谁校读志飞观争究包组造落视济喜离虽坏兴严";

const KANA: &str = "あいうえおかきくけこさしすせそたちつてとなにぬねのはひふへほまみむめもやゆよらりるれろわをんアイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワヲン";

const SYLLABLES: [&str; 24] = [
    "ka", "lo", "mi", "ra", "ten", "dor", "vi", "sa", "pel", "mun", "zor", "qui", "bel", "tas",
    "ron", "fe", "gu", "ni", "jo", "wex", "pu", "sil", "ver", "mo",
];

const LOG: [&str; 8] = [
    "INFO worker started",
    "DEBUG cache warm",
    "WARN slow tick",
    "INFO request served",
    "DEBUG queue drained",
    "INFO heartbeat ok",
    "WARN retry scheduled",
    "INFO snapshot written",
];

pub struct Vocab {
    pseudo: Vec<String>,
}

impl Vocab {
    pub fn new(rng: &mut Rng, size: usize) -> Self {
        let mut seen = std::collections::HashSet::new();
        let mut pseudo = Vec::with_capacity(size);
        while pseudo.len() < size {
            let parts = 2 + rng.below(3);
            let word: String = (0..parts).map(|_| *rng.pick(&SYLLABLES)).collect();
            if seen.insert(word.clone()) {
                pseudo.push(word);
            }
        }
        Vocab { pseudo }
    }

    fn words(&self, rng: &mut Rng, least: usize, spread: usize) -> String {
        let n = least + rng.below(spread);
        (0..n)
            .map(|_| self.pseudo[rng.zipf(self.pseudo.len())].as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn hex(rng: &mut Rng, len: usize) -> String {
    let mut s = format!("{:016x}{:016x}", rng.next(), rng.next());
    s.truncate(len);
    s
}

fn chars_from(rng: &mut Rng, pool: &[char], least: usize, spread: usize) -> String {
    let n = least + rng.below(spread);
    (0..n).map(|_| *rng.pick(pool)).collect()
}

fn hangul(rng: &mut Rng, least: usize, spread: usize) -> String {
    let n = least + rng.below(spread);
    (0..n)
        .map(|_| char::from_u32(0xAC00 + rng.below(11172) as u32).unwrap_or('가'))
        .collect()
}

pub enum Lang {
    En,
    Es,
    Zh,
    Ja,
    Ko,
    Path,
    Url,
    Code,
    Mail,
    Misc,
    Log,
}

pub fn lang_for(rng: &mut Rng, cjk_heavy: bool) -> Lang {
    if cjk_heavy {
        return match rng.below(100) {
            0..=39 => Lang::Zh,
            40..=64 => Lang::Ja,
            65..=79 => Lang::Ko,
            80..=89 => Lang::En,
            _ => Lang::Log,
        };
    }
    match rng.below(100) {
        0..=21 => Lang::En,
        22..=41 => Lang::Es,
        42..=50 => Lang::Zh,
        51..=57 => Lang::Ja,
        58..=62 => Lang::Ko,
        63..=70 => Lang::Path,
        71..=78 => Lang::Url,
        79..=86 => Lang::Code,
        87..=91 => Lang::Mail,
        92..=96 => Lang::Misc,
        _ => Lang::Log,
    }
}

pub struct Background<'a> {
    vocab: &'a Vocab,
    han: Vec<char>,
    kana: Vec<char>,
}

impl<'a> Background<'a> {
    pub fn new(vocab: &'a Vocab) -> Self {
        let banned: String = QUERIES
            .iter()
            .flat_map(|q| q.needles.iter().chain(q.decoys.iter()))
            .copied()
            .collect();
        let keep = |c: &char| !banned.contains(*c) || c.is_ascii();
        Background {
            vocab,
            han: HAN.chars().filter(keep).collect(),
            kana: KANA.chars().filter(keep).collect(),
        }
    }

    pub fn text(&self, rng: &mut Rng, lang: &Lang) -> String {
        let v = self.vocab;
        match lang {
            Lang::En => format!(
                "{} {} ref {}",
                sentences(rng, &EN, 1, 4),
                v.words(rng, 0, 12),
                hex(rng, 8)
            ),
            Lang::Es => format!("{} {}", sentences(rng, &ES, 1, 4), v.words(rng, 0, 10)),
            Lang::Zh => {
                let mut s = chars_from(rng, &self.han, 4, 30);
                s.push_str(&sentences(rng, &ZH, 1, 3).replace(' ', ""));
                s
            }
            Lang::Ja => {
                let mut s = chars_from(rng, &self.kana, 3, 12);
                s.push_str(&chars_from(rng, &self.han, 2, 8));
                s.push_str(&sentences(rng, &JA, 1, 3).replace(' ', ""));
                s
            }
            Lang::Ko => format!(
                "{} {} {}",
                sentences(rng, &KO, 1, 3),
                hangul(rng, 2, 4),
                hangul(rng, 2, 4)
            ),
            Lang::Path => {
                let w = v.words(rng, 3, 1).replace(' ', "/");
                if rng.below(2) == 0 {
                    format!(r"C:\Users\sam\{}\{}.txt", w.replace('/', "\\"), hex(rng, 6))
                } else {
                    format!("/home/sam/{w}/{}.md", hex(rng, 6))
                }
            }
            Lang::Url => format!(
                "https://{}.test/{}?id={}",
                v.words(rng, 1, 1),
                v.words(rng, 2, 1).replace(' ', "/"),
                hex(rng, 12)
            ),
            Lang::Code => {
                let a = v.words(rng, 1, 1);
                let b = v.words(rng, 1, 1);
                match rng.below(3) {
                    0 => format!("let {a}_{b} = {a}::new({});", rng.below(999)),
                    1 => format!("const {a}{} = {b}({});", capital(&b), rng.below(99)),
                    _ => format!("fn {a}() -> u32 {{ {} }}", rng.below(9999)),
                }
            }
            Lang::Mail => format!(
                "{}.{}@{}.test",
                v.words(rng, 1, 1),
                v.words(rng, 1, 1),
                v.words(rng, 1, 1)
            ),
            Lang::Misc => match rng.below(4) {
                0 => format!("#{}", hex(rng, 6).to_uppercase()),
                1 => format!(
                    "{}-{}-{}-{}",
                    hex(rng, 8),
                    hex(rng, 4),
                    hex(rng, 4),
                    hex(rng, 12)
                ),
                2 => format!(
                    "+56 9 {} {}",
                    1000 + rng.below(9000),
                    1000 + rng.below(9000)
                ),
                _ => format!(
                    "10.{}.{}.{}",
                    rng.below(255),
                    rng.below(255),
                    rng.below(255)
                ),
            },
            Lang::Log => {
                let lines = 40 + rng.below(120);
                (0..lines)
                    .map(|n| {
                        format!(
                            "2026-11-0{}T{:02}:{:02}:{:02} {} id={} {}",
                            1 + n % 9,
                            n % 24,
                            n % 60,
                            (n * 7) % 60,
                            rng.pick(&LOG),
                            hex(rng, 10),
                            v.words(rng, 2, 1)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        }
    }
}

fn capital(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

fn sentences(rng: &mut Rng, pool: &[&str], least: usize, spread: usize) -> String {
    let n = least + rng.below(spread);
    (0..n)
        .map(|_| *rng.pick(pool))
        .collect::<Vec<_>>()
        .join(" ")
}

fn is_cjk_text(s: &str) -> bool {
    s.chars().any(|c| ('\u{3040}'..='\u{9FFF}').contains(&c))
}

fn is_korean(s: &str) -> bool {
    s.chars().any(|c| ('\u{AC00}'..='\u{D7A3}').contains(&c))
}

fn wrap(rng: &mut Rng, bg: &Background<'_>, planted: &str) -> String {
    let (lang, joiner) = if is_korean(planted) {
        (Lang::Ko, " ")
    } else if is_cjk_text(planted) {
        if planted
            .chars()
            .any(|c| ('\u{3040}'..='\u{30FF}').contains(&c))
        {
            (Lang::Ja, "")
        } else {
            (Lang::Zh, "")
        }
    } else if planted.contains('/') || planted.contains('\\') || planted.contains('@') {
        (Lang::Misc, " ")
    } else if looks_spanish(planted) {
        (Lang::Es, " ")
    } else {
        (Lang::En, " ")
    };
    match rng.below(4) {
        0 => planted.to_owned(),
        1 => [bg.text(rng, &lang), planted.to_owned()].join(joiner),
        2 => [planted.to_owned(), bg.text(rng, &lang)].join(joiner),
        _ => [bg.text(rng, &lang), planted.to_owned(), bg.text(rng, &lang)].join(joiner),
    }
}

fn looks_spanish(text: &str) -> bool {
    const MARKS: &[&str] = &[
        "el", "la", "los", "las", "de", "del", "que", "ya", "hay", "te", "un", "una", "estoy",
        "esta",
    ];
    text.chars().any(|c| "áéíóúñ¿¡ÁÉÍÓÚÑ".contains(c))
        || fold(text)
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| MARKS.contains(&word))
}

pub const COPIES: usize = 3;

pub fn build(items: usize, seed: u64, cjk_heavy: bool) -> Corpus {
    let mut rng = Rng::new(seed);
    let vocab = Vocab::new(&mut rng, 30_000);
    let bg = Background::new(&vocab);
    let rels: Vec<&Rel> = QUERIES.iter().map(|q| &q.rel).collect();

    let mut planted: Vec<String> = Vec::new();
    for query in QUERIES {
        for text in query.needles.iter().chain(query.decoys.iter()) {
            for _ in 0..COPIES {
                planted.push(if query.class == crate::queries::Class::Short {
                    (*text).to_owned()
                } else {
                    wrap(&mut rng, &bg, text)
                });
            }
        }
    }
    let mut slots: Vec<Option<usize>> = vec![None; items];
    for (n, _) in planted.iter().enumerate() {
        loop {
            let at = rng.below(items);
            if slots[at].is_none() {
                slots[at] = Some(n);
                break;
            }
        }
    }

    let mut rejected = 0;
    let mut docs = Vec::with_capacity(items);
    for slot in slots {
        let doc = match slot {
            Some(n) => {
                let text = planted[n].clone();
                Doc {
                    folded: fold(&text),
                    text,
                    planted: true,
                }
            }
            None => loop {
                let lang = lang_for(&mut rng, cjk_heavy);
                let text = bg.text(&mut rng, &lang);
                let folded = fold(&text);
                let words = words_of(&folded);
                if rels.iter().any(|rel| holds(rel, &folded, &words)) {
                    rejected += 1;
                    continue;
                }
                break Doc {
                    text,
                    folded,
                    planted: false,
                };
            },
        };
        docs.push(doc);
    }

    let relevant = QUERIES
        .iter()
        .map(|query| {
            docs.iter()
                .enumerate()
                .filter(|(_, d)| d.planted && holds(&query.rel, &d.folded, &words_of(&d.folded)))
                .map(|(i, _)| i)
                .collect()
        })
        .collect();
    Corpus {
        docs,
        relevant,
        rejected,
    }
}

pub fn check_labels() -> Vec<String> {
    let mut wrong = Vec::new();
    for query in QUERIES {
        for (texts, want) in [(query.needles, true), (query.decoys, false)] {
            for text in texts {
                let folded = fold(text);
                if holds(&query.rel, &folded, &words_of(&folded)) != want {
                    wrong.push(format!("{} / {text}: expected {want}", query.text));
                }
            }
        }
    }
    wrong
}
