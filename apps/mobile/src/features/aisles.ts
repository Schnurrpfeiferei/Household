// Which section of a supermarket an item belongs to, from its name. A plain
// word list in the five languages: an item that matches nothing is "other"
// and is still shown, last. The lists are a heuristic, not a catalogue.

export const SECTIONS = [
  'produce',
  'bakery',
  'meat',
  'fish',
  'dairy',
  'frozen',
  'dry',
  'canned',
  'spices',
  'drinks',
  'snacks',
  'household',
  'other',
] as const;
export type Section = (typeof SECTIONS)[number];

type Words = Record<Exclude<Section, 'other'>, string>;

// Words are written without accents, separated by spaces. A word matches a
// word of the name when the name's word starts with it ("apple" finds
// "apples"); a word of 5 letters or more also matches inside a longer word
// ("milch" finds "vollmilch").
const WORDS: Record<string, Words> = {
  en: {
    frozen: 'frozen ice-cream icecream popsicle',
    canned: 'canned tinned tin can beans chickpeas lentils passata tomato-paste coconut-milk',
    produce: 'apple banana orange lemon lime pear grape berry strawberry blueberry raspberry melon avocado tomato cucumber lettuce salad spinach cabbage broccoli cauliflower carrot onion garlic potato pepper zucchini courgette eggplant aubergine mushroom celery leek herb basil parsley cilantro mint ginger fruit vegetable pumpkin beet radish corn peach plum cherry mango pineapple',
    bakery: 'bread roll bun baguette croissant bagel toast pastry cake',
    meat: 'beef pork chicken turkey lamb sausage bacon ham mince meat steak salami',
    fish: 'fish salmon tuna cod shrimp prawn trout seafood herring',
    dairy: 'milk cheese yogurt yoghurt butter cream egg eggs quark mozzarella parmesan feta',
    dry: 'pasta rice flour sugar noodle oats cereal muesli semolina couscous cornflour baking yeast lentil nuts almond',
    spices: 'salt pepper spice oil vinegar sauce ketchup mustard mayonnaise cinnamon paprika cumin oregano curry honey jam syrup stock bouillon',
    drinks: 'water juice wine beer coffee tea soda lemonade cola drink',
    snacks: 'chips crisps chocolate candy sweets cookie biscuit cracker snack',
    household: 'detergent soap shampoo toothpaste toilet tissue napkin sponge bag foil cleaner diaper',
  },
  de: {
    frozen: 'tiefkuhl tk-gemuse eis eiscreme',
    canned: 'dose dosen konserve bohnen kichererbsen linsen passata tomatenmark kokosmilch',
    produce: 'apfel banane orange zitrone limette birne traube beere erdbeere blaubeere himbeere melone avocado tomate gurke salat spinat kohl brokkoli blumenkohl karotte mohre zwiebel knoblauch kartoffel paprika zucchini aubergine pilz champignon sellerie lauch kraut basilikum petersilie koriander minze ingwer obst gemuse kurbis radieschen mais pfirsich pflaume kirsche mango ananas',
    bakery: 'brot brotchen semmel baguette croissant bagel toast geback kuchen',
    meat: 'rind schwein hahnchen huhn pute lamm wurst speck schinken hackfleisch fleisch steak salami',
    fish: 'fisch lachs thunfisch kabeljau garnele forelle meeresfruchte hering',
    dairy: 'milch kase joghurt butter sahne ei eier quark mozzarella parmesan feta',
    dry: 'nudel nudeln pasta reis mehl zucker hafer flocken mesli griess couscous starke backpulver hefe linsen nusse mandel',
    spices: 'salz pfeffer gewurz ol essig sosse ketchup senf mayonnaise zimt paprikapulver kreuzkummel oregano curry honig marmelade sirup brühe bruhe',
    drinks: 'wasser saft wein bier kaffee tee limonade cola getrank',
    snacks: 'chips schokolade bonbon susswaren keks kekse cracker snack',
    household: 'waschmittel seife shampoo zahnpasta toilettenpapier serviette schwamm tute folie reiniger windel',
  },
  es: {
    frozen: 'congelado congelada helado',
    canned: 'lata conserva alubias judias garbanzos lentejas tomate-frito leche-de-coco',
    produce: 'manzana platano banana naranja limon lima pera uva fresa arandano frambuesa melon aguacate tomate pepino lechuga ensalada espinaca col brocoli coliflor zanahoria cebolla ajo patata papa pimiento calabacin berenjena champinon seta apio puerro albahaca perejil cilantro menta jengibre fruta verdura calabaza remolacha rabano maiz melocoton ciruela cereza mango pina',
    bakery: 'pan bollo barra baguette croissant tostada bizcocho pastel',
    meat: 'ternera cerdo pollo pavo cordero salchicha chorizo bacon beicon jamon carne filete salami',
    fish: 'pescado salmon atun bacalao gamba camaron trucha marisco arenque',
    dairy: 'leche queso yogur mantequilla nata crema huevo huevos requeson mozzarella parmesano feta',
    dry: 'pasta arroz harina azucar fideos avena cereales muesli semola cuscus maicena levadura lentejas frutos-secos almendra',
    spices: 'sal pimienta especia aceite vinagre salsa ketchup mostaza mayonesa canela pimenton comino oregano curry miel mermelada jarabe caldo',
    drinks: 'agua zumo jugo vino cerveza cafe te refresco limonada cola bebida',
    snacks: 'patatas-fritas chocolate caramelo dulce galleta cracker snack aperitivo',
    household: 'detergente jabon champu dentifrico papel-higienico servilleta esponja bolsa aluminio limpiador panal',
  },
  fr: {
    frozen: 'surgele surgelee glace',
    canned: 'conserve boite haricots pois-chiches lentilles coulis concentre-de-tomate lait-de-coco',
    produce: 'pomme banane orange citron pomme poire raisin baie fraise myrtille framboise melon avocat tomate concombre laitue salade epinard chou brocoli chou-fleur carotte oignon ail patate pomme-de-terre poivron courgette aubergine champignon celeri poireau basilic persil coriandre menthe gingembre fruit legume citrouille betterave radis mais peche prune cerise mangue ananas',
    bakery: 'pain petit-pain baguette croissant bagel toast viennoiserie gateau',
    meat: 'boeuf porc poulet dinde agneau saucisse lard jambon viande steak salami',
    fish: 'poisson saumon thon cabillaud crevette truite fruits-de-mer hareng',
    dairy: 'lait fromage yaourt yogourt beurre creme oeuf oeufs mozzarella parmesan feta',
    dry: 'pates riz farine sucre nouilles avoine cereales muesli semoule couscous maizena levure lentilles noix amande',
    spices: 'sel poivre epice huile vinaigre sauce ketchup moutarde mayonnaise cannelle paprika cumin origan curry miel confiture sirop bouillon',
    drinks: 'eau jus vin biere cafe the soda limonade cola boisson',
    snacks: 'chips chocolat bonbon biscuit cracker snack',
    household: 'lessive savon shampoing dentifrice papier-toilette serviette eponge sac aluminium nettoyant couche',
  },
  it: {
    frozen: 'surgelato surgelata gelato',
    canned: 'scatola scatoletta conserva fagioli ceci lenticchie passata concentrato-di-pomodoro latte-di-cocco',
    produce: 'mela banana arancia limone lime pera uva frutti-di-bosco fragola mirtillo lampone melone avocado pomodoro cetriolo lattuga insalata spinaci cavolo broccoli cavolfiore carota cipolla aglio patata peperone zucchina melanzana fungo champignon sedano porro basilico prezzemolo coriandolo menta zenzero frutta verdura zucca barbabietola ravanello mais pesca prugna ciliegia mango ananas',
    bakery: 'pane panino baguette cornetto croissant bagel toast pasticceria torta',
    meat: 'manzo maiale pollo tacchino agnello salsiccia pancetta prosciutto carne bistecca salame macinato',
    fish: 'pesce salmone tonno merluzzo gambero trota frutti-di-mare aringa',
    dairy: 'latte formaggio yogurt burro panna uovo uova ricotta mozzarella parmigiano feta',
    dry: 'pasta riso farina zucchero noodles avena cereali muesli semola cuscus maizena lievito lenticchie noci mandorla',
    spices: 'sale pepe spezia olio aceto salsa ketchup senape maionese cannella paprika cumino origano curry miele marmellata sciroppo brodo',
    drinks: 'acqua succo vino birra caffe te bibita limonata cola bevanda',
    snacks: 'patatine cioccolato caramella dolci biscotto cracker snack',
    household: 'detersivo sapone shampoo dentifricio carta-igienica tovagliolo spugna sacchetto alluminio detergente pannolino',
  },
};

const ORDER: Exclude<Section, 'other'>[] = ['frozen', 'canned', 'produce', 'bakery', 'meat', 'fish', 'dairy', 'dry', 'spices', 'drinks', 'snacks', 'household'];

/** Lower case, no accents, hyphens and punctuation turned into spaces. */
function plain(text: string): string {
  return text
    .toLowerCase()
    .normalize('NFD')
    .replace(/[̀-ͯ]/gu, '')
    .replace(/[^\p{L}\p{N}]+/gu, ' ')
    .trim();
}

const compiled = Object.fromEntries(
  Object.entries(WORDS).map(([language, words]) => [
    language,
    ORDER.map((section) => ({
      section,
      words: words[section].split(' ').map((w) => plain(w)),
    })),
  ]),
);

/** The section of an item, by the word lists of every language: people mix languages, and a word of one rarely means something else in another. */
export function sectionOf(name: string): Section {
  const text = plain(name);
  if (!text) return 'other';
  const tokens = text.split(' ');
  const padded = ` ${text} `;
  for (const lists of Object.values(compiled)) {
    for (const { section, words } of lists) {
      for (const word of words) {
        if (!word) continue;
        // A word of several parts ("coconut milk") is looked for as it stands.
        if (word.includes(' ')) {
          if (padded.includes(` ${word} `)) return section;
          continue;
        }
        for (const token of tokens) {
          if (token === word || (word.length >= 3 && token.startsWith(word)) || (word.length >= 5 && token.includes(word))) return section;
        }
      }
    }
  }
  return 'other';
}
