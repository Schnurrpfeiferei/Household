//! A recipe from schema.org data (JSON-LD) on a page. The same reading as the
//! app's file import (`recipeFiles.ts`): what the page does not say stays empty.

use serde_json::Value;

use crate::protocol::recipe::{
    CUISINE_TAGS, DIET_TAGS, DISH_TAGS, Ingredient, IngredientGroup, MAX_NUTRITION, MEAL_TAGS,
    NUTRITION_TAGS, Nutrition, RecipeFields, StepGroup, TIME_TAGS, UNITS,
};

/// Lower case letters and digits only, accents removed from the common ones.
fn squash(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'ä' | 'á' | 'à' | 'â' => 'a',
            'ö' | 'ó' | 'ò' | 'ô' => 'o',
            'ü' | 'ú' | 'ù' | 'û' => 'u',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' => 'i',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        })
        .filter(char::is_ascii_alphanumeric)
        .collect()
}

const UNIT_WORDS: &[(&str, &[&str])] = &[
    ("g", &["gram", "grams", "gramm", "gr", "grammes"]),
    (
        "kg",
        &["kilo", "kilos", "kilogram", "kilograms", "kilogramm"],
    ),
    ("oz", &["ounce", "ounces", "unze", "unzen"]),
    ("lb", &["lbs", "pound", "pounds", "pfund"]),
    (
        "ml",
        &[
            "milliliter",
            "millilitre",
            "milliliters",
            "millilitres",
            "millilitro",
        ],
    ),
    (
        "l",
        &["liter", "litre", "liters", "litres", "litro", "litros"],
    ),
    ("fl_oz", &["floz", "fluidounce", "fluidounces"]),
    (
        "cup",
        &["cups", "tasse", "tassen", "taza", "tazas", "tazze"],
    ),
    (
        "tsp",
        &[
            "teaspoon",
            "teaspoons",
            "tl",
            "teeloffel",
            "cdta",
            "cucchiaino",
            "cuillereacafe",
            "cac",
        ],
    ),
    (
        "tbsp",
        &[
            "tablespoon",
            "tablespoons",
            "el",
            "essloffel",
            "cda",
            "cucchiaio",
            "cuillereasoupe",
            "cas",
        ],
    ),
    (
        "piece",
        &[
            "pieces", "pc", "pcs", "stuck", "stucke", "unidad", "unidades", "pezzo", "pezzi",
        ],
    ),
    ("pinch", &["pinches", "prise", "prisen", "pizca", "pizzico"]),
    (
        "clove",
        &[
            "cloves", "zehe", "zehen", "diente", "dientes", "gousse", "gousses", "spicchio",
            "spicchi",
        ],
    ),
    (
        "slice",
        &[
            "slices", "scheibe", "scheiben", "rodaja", "rodajas", "tranche", "tranches", "fetta",
            "fette",
        ],
    ),
    (
        "can",
        &[
            "cans", "tin", "tins", "dose", "dosen", "lata", "latas", "boite", "boites", "lattina",
            "lattine",
        ],
    ),
    (
        "pack",
        &[
            "packs",
            "package",
            "packages",
            "packet",
            "packung",
            "packungen",
            "paquete",
            "paquetes",
            "paquet",
            "paquets",
            "confezione",
            "confezioni",
        ],
    ),
    (
        "bunch",
        &[
            "bunches", "bund", "bunde", "manojo", "manojos", "botte", "bottes", "mazzetto",
            "mazzetti",
        ],
    ),
];

const TAG_WORDS: &[(&str, &[&str])] = &[
    (
        "main",
        &[
            "maincourse",
            "mainmeal",
            "entree",
            "dinner",
            "mains",
            "hauptgericht",
            "plato principal",
            "plat principal",
            "piatto principale",
        ],
    ),
    (
        "starter",
        &[
            "appetizer",
            "appetiser",
            "appetizers",
            "starters",
            "vorspeise",
        ],
    ),
    ("dessert", &["desserts", "sweet", "nachtisch", "nachspeise"]),
    ("soup", &["soups", "suppe"]),
    ("salad", &["salads", "salat"]),
    ("drink", &["drinks", "beverage", "beverages", "getrank"]),
    ("baking", &["bakery", "bakedgoods", "backen"]),
    ("vegetarian", &["veggie", "vegetarisch"]),
    ("vegan", &["vegano", "veganistisch"]),
    ("gluten_free", &["glutenfree", "sansgluten", "glutenfrei"]),
    (
        "dairy_free",
        &["dairyfree", "lactosefree", "lactosefrei", "laktosefrei"],
    ),
    ("breakfast", &["brunch", "fruhstuck"]),
    ("midday", &["lunch", "noon", "mittagessen"]),
    ("snack", &["snacks"]),
    ("italian", &["italienisch", "italiana", "italien"]),
    ("french", &["franzosisch", "francesa", "francais"]),
    ("german", &["deutsch", "alemana", "allemand"]),
    ("spanish", &["spanisch", "espanola"]),
    ("asian", &["asiatisch"]),
    ("mexican", &["mexikanisch"]),
    ("american", &["amerikanisch"]),
    ("indian", &["indisch"]),
];

/// The unit key for a spelling, or `None` when it is not one we know.
pub fn fit_unit(text: &str) -> Option<&'static str> {
    let word = squash(text);
    if word.is_empty() {
        return None;
    }
    UNITS
        .iter()
        .find(|unit| squash(unit) == word)
        .or_else(|| {
            UNIT_WORDS
                .iter()
                .find(|(_, words)| words.contains(&word.as_str()))
                .map(|(key, _)| key)
        })
        .copied()
        .or_else(|| {
            // "c" is a cup, but only where it is the whole spelling.
            (word == "c").then_some("cup")
        })
}

/// The tag key for a spelling, or `None`.
pub fn fit_tag(text: &str) -> Option<&'static str> {
    let word = squash(text);
    if word.is_empty() {
        return None;
    }
    let keys = [
        CUISINE_TAGS,
        DISH_TAGS,
        DIET_TAGS,
        NUTRITION_TAGS,
        TIME_TAGS,
        MEAL_TAGS,
    ];
    keys.iter()
        .flat_map(|list| list.iter())
        .find(|tag| squash(tag) == word)
        .or_else(|| {
            TAG_WORDS
                .iter()
                .find(|(_, words)| words.iter().any(|w| squash(w) == word))
                .map(|(key, _)| key)
        })
        .copied()
}

/// At most one meal tag; the first stays. Also drops repeats.
pub fn tidy_tags(tags: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for tag in tags {
        let is_meal = MEAL_TAGS.contains(&tag.as_str());
        if out.contains(&tag) || (is_meal && out.iter().any(|t| MEAL_TAGS.contains(&t.as_str()))) {
            continue;
        }
        out.push(tag);
    }
    out
}

fn text_of(value: &Value) -> Option<String> {
    match value {
        Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_owned()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn list_of(value: Option<&Value>) -> Vec<&Value> {
    match value {
        Some(Value::Array(items)) => items.iter().collect(),
        Some(Value::Null) | None => Vec::new(),
        Some(other) => vec![other],
    }
}

fn strip_html(text: &str) -> String {
    super::html::to_text(text)
}

/// Minutes of an ISO 8601 duration such as `PT1H30M`; `None` when it is not one.
pub fn parse_duration(text: &str) -> Option<u32> {
    let upper = text.trim().to_ascii_uppercase();
    let rest = upper.strip_prefix('P')?;
    let (date, time) = match rest.split_once('T') {
        Some((d, t)) => (d, t),
        None => (rest, ""),
    };
    let mut minutes: u64 = 0;
    let mut number = String::new();
    for c in date.chars() {
        match c {
            '0'..='9' => number.push(c),
            'D' => {
                minutes += number.parse::<u64>().ok()? * 1440;
                number.clear();
            }
            _ => return None,
        }
    }
    if !number.is_empty() {
        return None;
    }
    for c in time.chars() {
        match c {
            '0'..='9' => number.push(c),
            'H' => {
                minutes += number.parse::<u64>().ok()? * 60;
                number.clear();
            }
            'M' => {
                minutes += number.parse::<u64>().ok()?;
                number.clear();
            }
            'S' => number.clear(),
            _ => return None,
        }
    }
    if !number.is_empty() {
        return None;
    }
    u32::try_from(minutes).ok().filter(|m| *m > 0)
}

/// An amount such as `2`, `1.5`, `1/2`, or the vulgar fractions.
fn parse_amount(text: &str) -> Option<f64> {
    let fraction = match text {
        "½" => Some(0.5),
        "⅓" => Some(1.0 / 3.0),
        "⅔" => Some(2.0 / 3.0),
        "¼" => Some(0.25),
        "¾" => Some(0.75),
        "⅛" => Some(0.125),
        _ => None,
    };
    if fraction.is_some() {
        return fraction;
    }
    if let Some((a, b)) = text.split_once('/') {
        let (a, b) = (a.parse::<f64>().ok()?, b.parse::<f64>().ok()?);
        return (b != 0.0).then_some(a / b);
    }
    let text = text.replace(',', ".");
    text.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// Splits "500 g flour" into amount, unit and name. An amount or a unit that
/// is not there stays empty, and a line that cannot be split stays whole.
pub fn parse_ingredient_line(line: &str) -> Ingredient {
    let text = line.split_whitespace().collect::<Vec<_>>().join(" ");
    let words: Vec<&str> = text.split(' ').collect();
    let mut amount = 0.0;
    let mut used = 0;
    for word in &words {
        // "1½" is one word: a number followed by a vulgar fraction.
        let (head, tail) = match word.char_indices().find(|(_, c)| "½⅓⅔¼¾⅛".contains(*c)) {
            Some((i, _)) if i > 0 => (&word[..i], Some(&word[i..])),
            _ => (*word, None),
        };
        let Some(first) = parse_amount(head) else {
            break;
        };
        let more = match tail {
            Some(t) => match parse_amount(t) {
                Some(n) => n,
                None => break,
            },
            None => 0.0,
        };
        amount += first + more;
        used += 1;
    }
    if used == 0 || amount <= 0.0 || used > 2 {
        return Ingredient {
            name: text,
            ..Ingredient::default()
        };
    }
    let rest = &words[used..];
    let first = rest.first().map(|w| w.trim_end_matches(['.', ',']));
    let unit = first.and_then(fit_unit);
    let name_words = if unit.is_some() { &rest[1..] } else { rest };
    let mut name = name_words.join(" ");
    if let Some(stripped) = name.strip_prefix("of ") {
        name = stripped.to_owned();
    }
    let name = name.trim().to_owned();
    if name.is_empty() {
        return Ingredient {
            name: text,
            ..Ingredient::default()
        };
    }
    Ingredient {
        name,
        amount: Some(amount),
        unit: unit.map(str::to_owned),
        note: None,
    }
}

fn instructions(value: Option<&Value>) -> Vec<StepGroup> {
    let mut groups = Vec::new();
    let mut loose: Vec<String> = Vec::new();
    let flush = |loose: &mut Vec<String>, groups: &mut Vec<StepGroup>| {
        if !loose.is_empty() {
            groups.push(StepGroup {
                name: None,
                steps: std::mem::take(loose),
            });
        }
    };
    for item in list_of(value) {
        match item {
            Value::String(s) => loose.extend(
                s.split('\n')
                    .map(strip_html)
                    .filter(|line| !line.is_empty()),
            ),
            Value::Object(o) => {
                let section = o.get("@type").is_some_and(|t| type_is(t, "HowToSection"))
                    || o.get("itemListElement").is_some_and(Value::is_array);
                if section {
                    flush(&mut loose, &mut groups);
                    let steps = instructions(o.get("itemListElement"))
                        .into_iter()
                        .flat_map(|g| g.steps)
                        .collect();
                    groups.push(StepGroup {
                        name: o.get("name").and_then(text_of),
                        steps,
                    });
                } else if let Some(text) = o
                    .get("text")
                    .and_then(text_of)
                    .or_else(|| o.get("name").and_then(text_of))
                {
                    loose.push(strip_html(&text));
                }
            }
            _ => {}
        }
    }
    flush(&mut loose, &mut groups);
    groups
}

fn type_is(value: &Value, name: &str) -> bool {
    match value {
        Value::String(s) => s == name,
        Value::Array(items) => items.iter().any(|v| type_is(v, name)),
        _ => false,
    }
}

fn first_number(value: Option<&Value>) -> Option<f64> {
    let text = match value? {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => return None,
    };
    let digits: String = text
        .trim_start_matches(|c: char| !c.is_ascii_digit())
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    digits
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && (0.0..=MAX_NUTRITION).contains(n))
}

/// A recipe from one schema.org object of type Recipe. `None` without a name.
pub fn from_schema(raw: &serde_json::Map<String, Value>) -> Option<RecipeFields> {
    let title = raw.get("name").and_then(text_of).map(|t| strip_html(&t))?;
    let yield_ = match raw.get("recipeYield") {
        Some(Value::Array(items)) => items.first(),
        other => other,
    };
    let servings = first_number(yield_).map(|n| n as u32).filter(|n| *n > 0);
    let keywords: Vec<String> = match raw.get("keywords") {
        Some(Value::String(s)) => s.split(',').map(str::to_owned).collect(),
        other => list_of(other).into_iter().filter_map(text_of).collect(),
    };
    let tags = tidy_tags(
        keywords
            .into_iter()
            .chain(
                list_of(raw.get("recipeCategory"))
                    .into_iter()
                    .filter_map(text_of),
            )
            .chain(
                list_of(raw.get("recipeCuisine"))
                    .into_iter()
                    .filter_map(text_of),
            )
            .filter_map(|t| fit_tag(&t).map(str::to_owned))
            .collect(),
    );
    let nutrition = raw
        .get("nutrition")
        .and_then(Value::as_object)
        .map(|n| Nutrition {
            calories: first_number(n.get("calories")),
            protein: first_number(n.get("proteinContent")),
            carbs: first_number(n.get("carbohydrateContent")),
            fat: first_number(n.get("fatContent")),
            fiber: first_number(n.get("fiberContent")),
            sugar: first_number(n.get("sugarContent")),
            estimated: false,
        });
    let lines: Vec<Ingredient> = list_of(raw.get("recipeIngredient"))
        .into_iter()
        .filter_map(text_of)
        .map(|line| parse_ingredient_line(&strip_html(&line)))
        .collect();
    let minutes = |key: &str| {
        raw.get(key)
            .and_then(Value::as_str)
            .and_then(parse_duration)
    };
    Some(RecipeFields {
        title,
        description: raw
            .get("description")
            .and_then(text_of)
            .map(|d| strip_html(&d))
            .filter(|d| !d.is_empty()),
        servings,
        prep_minutes: minutes("prepTime"),
        cook_minutes: minutes("cookTime"),
        ingredient_groups: vec![IngredientGroup {
            name: None,
            ingredients: lines,
        }],
        step_groups: instructions(raw.get("recipeInstructions")),
        tags,
        nutrition: nutrition.filter(|n| !n.is_empty()),
        source: None,
    })
}

/// Every Recipe object in a parsed JSON-LD value: one, a list, or a `@graph`.
pub fn find_recipes(value: &Value) -> Vec<&serde_json::Map<String, Value>> {
    match value {
        Value::Array(items) => items.iter().flat_map(find_recipes).collect(),
        Value::Object(o) => {
            if o.get("@type").is_some_and(|t| type_is(t, "Recipe")) {
                vec![o]
            } else if let Some(graph) = o.get("@graph") {
                find_recipes(graph)
            } else {
                Vec::new()
            }
        }
        _ => Vec::new(),
    }
}

/// What a page's data gives: the recipe, and whether it is complete enough to
/// import without an AI (a title, an ingredient and a step).
pub struct Extracted {
    pub recipe: RecipeFields,
    pub complete: bool,
}

pub fn has_ingredients(recipe: &RecipeFields) -> bool {
    recipe
        .ingredient_groups
        .iter()
        .any(|g| g.ingredients.iter().any(|i| !i.name.trim().is_empty()))
}

pub fn has_steps(recipe: &RecipeFields) -> bool {
    recipe
        .step_groups
        .iter()
        .any(|g| g.steps.iter().any(|s| !s.trim().is_empty()))
}

/// The first recipe the page's JSON-LD blocks hold.
pub fn extract(blocks: &[String]) -> Option<Extracted> {
    for block in blocks {
        let Ok(value) = serde_json::from_str::<Value>(block.trim()) else {
            continue;
        };
        for object in find_recipes(&value) {
            if let Some(recipe) = from_schema(object) {
                let complete = has_ingredients(&recipe) && has_steps(&recipe);
                return Some(Extracted { recipe, complete });
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn durations() {
        assert_eq!(parse_duration("PT1H30M"), Some(90));
        assert_eq!(parse_duration("pt45m"), Some(45));
        assert_eq!(parse_duration("P1DT2H"), Some(1560));
        assert_eq!(parse_duration("PT0M"), None);
        assert_eq!(parse_duration("soon"), None);
        assert_eq!(parse_duration("PT1X"), None);
    }

    #[test]
    fn ingredient_lines() {
        let i = parse_ingredient_line("500 g flour");
        assert_eq!(
            (i.amount, i.unit.as_deref(), i.name.as_str()),
            (Some(500.0), Some("g"), "flour")
        );
        let i = parse_ingredient_line("1 1/2 cups sugar");
        assert_eq!(
            (i.amount, i.unit.as_deref(), i.name.as_str()),
            (Some(1.5), Some("cup"), "sugar")
        );
        let i = parse_ingredient_line("½ tsp salt");
        assert_eq!(
            (i.amount, i.unit.as_deref(), i.name.as_str()),
            (Some(0.5), Some("tsp"), "salt")
        );
        let i = parse_ingredient_line("3 eggs");
        assert_eq!(
            (i.amount, i.unit.as_deref(), i.name.as_str()),
            (Some(3.0), None, "eggs")
        );
        let i = parse_ingredient_line("2 EL Öl");
        assert_eq!(
            (i.amount, i.unit.as_deref(), i.name.as_str()),
            (Some(2.0), Some("tbsp"), "Öl")
        );
        // Nothing is guessed: no amount, no unit.
        let i = parse_ingredient_line("salt to taste");
        assert_eq!(
            (i.amount, i.unit.as_deref(), i.name.as_str()),
            (None, None, "salt to taste")
        );
        let i = parse_ingredient_line("200 g");
        assert_eq!((i.amount, i.name.as_str()), (None, "200 g"));
    }

    #[test]
    fn a_complete_page_recipe() {
        let block = json!({
            "@context": "https://schema.org",
            "@graph": [
                {"@type": "WebSite", "name": "x"},
                {"@type": ["Recipe"], "name": "Pancakes", "recipeYield": "4 servings",
                 "prepTime": "PT10M", "cookTime": "PT20M",
                 "recipeCategory": "Dessert", "keywords": "vegetarian, easy",
                 "recipeIngredient": ["200 g flour", "2 eggs"],
                 "recipeInstructions": [{"@type": "HowToStep", "text": "Mix."}, {"@type": "HowToStep", "text": "Fry."}],
                 "nutrition": {"calories": "250 kcal", "fatContent": "9 g"}}
            ]
        })
        .to_string();
        let got = extract(&[block]).unwrap();
        assert!(got.complete);
        let r = got.recipe;
        assert_eq!(r.title, "Pancakes");
        assert_eq!(
            (r.servings, r.prep_minutes, r.cook_minutes),
            (Some(4), Some(10), Some(20))
        );
        assert_eq!(r.tags, vec!["vegetarian", "dessert"]);
        assert_eq!(r.ingredient_groups[0].ingredients.len(), 2);
        assert_eq!(r.step_groups[0].steps, vec!["Mix.", "Fry."]);
        let n = r.nutrition.unwrap();
        assert_eq!(
            (n.calories, n.fat, n.protein, n.estimated),
            (Some(250.0), Some(9.0), None, false)
        );
    }

    #[test]
    fn an_incomplete_recipe_is_found_but_not_complete() {
        let block =
            json!({"@type": "Recipe", "name": "Soup", "recipeIngredient": ["water"]}).to_string();
        let got = extract(&[block]).unwrap();
        assert!(!got.complete);
        assert!(
            extract(&[
                "not json".to_owned(),
                json!({"@type": "Article"}).to_string()
            ])
            .is_none()
        );
    }

    #[test]
    fn sections_of_steps() {
        let value = json!([
            "Preheat.",
            {"@type": "HowToSection", "name": "Dough", "itemListElement": [{"@type": "HowToStep", "text": "Knead."}]}
        ]);
        let groups = instructions(Some(&value));
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[1].name.as_deref(), Some("Dough"));
    }
}
