//! Novedades de la app, para quien la usa (no para desarrolladores). Se muestran en la Ayuda,
//! las más recientes primero. Cada pull request con un cambio que se vea en la app agrega aquí
//! su línea, en los tres idiomas (el registro técnico sigue en COMPLETADOS.md).

use crate::form::Screen;
use crate::i18n::Lang;

/// Dónde aplica una novedad.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Where {
    /// En la web y en Android.
    Both,
    /// Solo en la web.
    Web,
    /// Solo en la app de Android.
    Android,
}

/// Una novedad: versión, dónde aplica, la calculadora de la que habla (si es una sola) y el
/// texto en español, inglés y portugués.
pub struct Item {
    pub version: &'static str,
    pub place: Where,
    pub screen: Option<Screen>,
    pub text: [&'static str; 3],
}

/// Cuántas novedades se muestran como máximo.
pub const SHOWN: usize = 5;

pub const ITEMS: &[Item] = &[
    Item {
        version: "0.12.0",
        place: Where::Web,
        screen: Some(Screen::Prover),
        text: [
            "Probador: volumen base pesando el agua (método gravimétrico, MPMS 4.9.4), en unidades de campo o SI, también con detectores externos y con tanques.",
            "Prover: base volume by weighing the water (gravimetric method, MPMS 4.9.4), in field or SI units, also with external detectors and with tanks.",
            "Provador: volume base pesando a água (método gravimétrico, MPMS 4.9.4), em unidades de campo ou SI, também com detectores externos e com tanques.",
        ],
    },
    Item {
        version: "0.12.0",
        place: Where::Web,
        screen: Some(Screen::Master),
        text: [
            "Calculadora nueva, Medidor maestro (MPMS 12.2.5): volumen base de un probador de campo en tres pasos, con la repetibilidad y las reglas de cada uno.",
            "New calculator, Master meter (MPMS 12.2.5): base volume of a field prover in three steps, with the repeatability and rules of each one.",
            "Calculadora nova, Medidor mestre (MPMS 12.2.5): volume base de um provador de campo em três passos, com a repetibilidade e as regras de cada um.",
        ],
    },
    Item {
        version: "0.12.0",
        place: Where::Web,
        screen: Some(Screen::Gas),
        text: [
            "Calculadora nueva, Gas natural (MPMS 14.5, GPA 2172): poder calorífico, densidad relativa, compresibilidad y líquidos de un gas a partir de su composición, seco o con agua.",
            "New calculator, Natural gas (MPMS 14.5, GPA 2172): heating value, relative density, compressibility and liquids of a gas from its composition, dry or with water.",
            "Calculadora nova, Gás natural (MPMS 14.5, GPA 2172): poder calorífico, densidade relativa, compressibilidade e líquidos de um gás a partir da sua composição, seco ou com água.",
        ],
    },
    Item {
        version: "0.12.0",
        place: Where::Web,
        screen: Some(Screen::Orifice),
        text: [
            "Calculadora nueva, Placa de orificio (MPMS 14.3, AGA 3): caudal de gas natural o de un líquido, en unidades de campo o SI, y cuánto puede variar según tus equipos.",
            "New calculator, Orifice meter (MPMS 14.3, AGA 3): flow of natural gas or a liquid, in field or SI units, and how much it can vary with your devices.",
            "Calculadora nova, Placa de orifício (MPMS 14.3, AGA 3): vazão de gás natural ou de um líquido, em unidades de campo ou SI, e quanto pode variar conforme os seus equipamentos.",
        ],
    },
    Item {
        version: "0.11.3",
        place: Where::Web,
        screen: Some(Screen::Fluids),
        text: [
            "En Agua y etanol, mezclas para quien mezcla y mide (escenarios 1 a 3 de MPMS 11.3.4): con las corrientes medidas salen el volumen, la densidad y el % de etanol de la mezcla, y cuánta gasolina base entró.",
            "In Water and ethanol, blends for those who blend and measure (scenarios 1 to 3 of MPMS 11.3.4): from the measured streams you get the blend's volume, density and ethanol %, and how much gasoline base went in.",
            "Em Água e etanol, misturas para quem mistura e mede (cenários 1 a 3 da MPMS 11.3.4): com as correntes medidas saem o volume, a densidade e o % de etanol da mistura, e quanta gasolina base entrou.",
        ],
    },
    Item {
        version: "0.11.3",
        place: Where::Web,
        screen: Some(Screen::Vcf),
        text: [
            "En Volumen (VCF), una tabla corta con tu temperatura y tu densidad en el centro y sus vecinas alrededor: se ve cuánto cambia el factor si la lectura varía un poco.",
            "In Volume (VCF), a short table with your temperature and density in the center and their neighbors around: see how much the factor changes if the reading varies a little.",
            "Em Volume (VCF), uma tabela curta com a sua temperatura e a sua densidade no centro e as vizinhas ao redor: dá para ver quanto o fator muda se a leitura variar um pouco.",
        ],
    },
    Item {
        version: "0.11.2",
        place: Where::Web,
        screen: None,
        text: [
            "Las quince calculadoras se revisaron contra sus normas: más avisos cuando un dato no puede ser o la norma no lo cubre, y errores que dicen la sección.",
            "All fifteen calculators were checked against their standards: more warnings when a value cannot be right or the standard does not cover it, and errors that name the section.",
            "As quinze calculadoras foram conferidas com as suas normas: mais avisos quando um dado não pode ser ou a norma não o cobre, e erros que dizem a seção.",
        ],
    },
    Item {
        version: "0.11.2",
        place: Where::Web,
        screen: Some(Screen::Prover),
        text: [
            "Probador calcula tanques abiertos con sus escalas y el BPV objetivo (MPMS 12.2.4), y cada medida de prueba puede llevar su propio coeficiente.",
            "Prover calculates open tanks with their scales and the target BPV (MPMS 12.2.4), and each test measure can have its own coefficient.",
            "Provador calcula tanques abertos com as suas escalas e o BPV alvo (MPMS 12.2.4), e cada medida de prova pode ter o seu próprio coeficiente.",
        ],
    },
    Item {
        version: "0.11.2",
        place: Where::Web,
        screen: Some(Screen::Marine),
        text: [
            "En Medición marina, el factor de experiencia del buque resta el OBQ o ROB si lo escribes y deja fuera los viajes con error grueso, como pide MPMS 17.9.",
            "In Marine measurement, the vessel experience factor deducts the OBQ or ROB if you type it and leaves out voyages with a gross error, as MPMS 17.9 asks.",
            "Em Medição marítima, o fator de experiência do navio subtrai o OBQ ou ROB se você o digitar e deixa de fora as viagens com erro grosseiro, como pede a MPMS 17.9.",
        ],
    },
    Item {
        version: "0.11.2",
        place: Where::Both,
        screen: Some(Screen::Api),
        text: [
            "Gravedad API avisa si la referencia de la escala del hidrómetro o el menisco se salen de lo usual.",
            "API Gravity warns you if the hydrometer scale reference or the meniscus is outside the usual values.",
            "Gravidade API avisa se a referência da escala do densímetro ou o menisco saem do usual.",
        ],
    },
    Item {
        version: "0.11.0",
        place: Where::Web,
        screen: Some(Screen::Evap),
        text: [
            "Calculadora nueva, Pérdidas por evaporación (MPMS 19.1): cuánto pierde al año un tanque de techo fijo, en reposo y al llenarse, con los datos del producto y del clima que escribas.",
            "New calculator, Evaporative losses (MPMS 19.1): how much a fixed-roof tank loses in a year, standing and when filling, with the product and weather data you type.",
            "Calculadora nova, Perdas por evaporação (MPMS 19.1): quanto perde por ano um tanque de teto fixo, em repouso e ao encher, com os dados do produto e do clima que você digitar.",
        ],
    },
    Item {
        version: "0.11.0",
        place: Where::Web,
        screen: Some(Screen::Truck),
        text: [
            "Calculadora nueva, Carga de crudo a camión (MPMS 18.2): volumen neto con niveles del tanque o con medidor, cuánto puede variar y qué equipo pesa más en esa incertidumbre.",
            "New calculator, Crude oil loading to truck (MPMS 18.2): net volume from tank levels or a meter, how much it can vary and which device weighs most in that uncertainty.",
            "Calculadora nova, Carga de petróleo em caminhão (MPMS 18.2): volume líquido com níveis do tanque ou com medidor, quanto pode variar e qual equipamento pesa mais nessa incerteza.",
        ],
    },
    Item {
        version: "0.11.0",
        place: Where::Web,
        screen: Some(Screen::Htg),
        text: [
            "Calculadora nueva, Masa por presión hidrostática (MPMS 16.2): densidad, nivel y masa de un tanque con sensores de presión, con techo fijo o flotante, y exactitud de la masa.",
            "New calculator, Mass by hydrostatic pressure (MPMS 16.2): density, level and mass of a tank with pressure sensors, fixed or floating roof, and accuracy of the mass.",
            "Calculadora nova, Massa por pressão hidrostática (MPMS 16.2): densidade, nível e massa de um tanque com sensores de pressão, com teto fixo ou flutuante, e exatidão da massa.",
        ],
    },
    Item {
        version: "0.11.0",
        place: Where::Web,
        screen: Some(Screen::Recon),
        text: [
            "Calculadora nueva, Conciliación de oleoductos (MPMS 23.1): pérdida o ganancia de un periodo, porcentajes acumulados, límites de control con aviso de puntos fuera o en racha, y recta de tendencia con su correlación.",
            "New calculator, Pipeline reconciliation (MPMS 23.1): loss or gain of a period, cumulative percentages, control limits that flag points outside or in a run, and trend line with its correlation.",
            "Calculadora nova, Conciliação de oleodutos (MPMS 23.1): perda ou ganho de um período, porcentagens acumuladas, limites de controle com aviso de pontos fora ou em sequência, e reta de tendência com a sua correlação.",
        ],
    },
    Item {
        version: "0.11.0",
        place: Where::Web,
        screen: Some(Screen::Strapping),
        text: [
            "Calculadora nueva, Aforo de tanques (MPMS 2.2A): años hasta la próxima calibración, circunferencia medida a interior, volumen por pulgada de cada anillo, cinta, lámina e inclinación.",
            "New calculator, Tank strapping (MPMS 2.2A): years to the next calibration, measured to internal circumference, volume per inch of each ring, tape, shell and tilt.",
            "Calculadora nova, Arqueação de tanques (MPMS 2.2A): anos até a próxima calibração, circunferência medida para interna, volume por polegada de cada anel, trena, costado e inclinação.",
        ],
    },
    Item {
        version: "0.10.10",
        place: Where::Web,
        screen: Some(Screen::Meter),
        text: [
            "Medidor: si el contador dio la vuelta (el cierre es menor que la apertura), escribe en qué lectura vuelve a cero y el volumen indicado sale bien.",
            "Meter: if the counter rolled over (the closing reading is less than the opening one), enter the reading where it goes back to zero and the indicated volume comes out right.",
            "Medidor: se o contador deu a volta (o fechamento é menor que a abertura), escreva em que leitura volta a zero e o volume indicado sai certo.",
        ],
    },
    Item {
        version: "0.10.10",
        place: Where::Web,
        screen: Some(Screen::Prover),
        text: [
            "Probador: si un llenado no trae el CTDW, se calcula con MPMS 11.4.1 desde las temperaturas del agua, con su paso y una nota.",
            "Prover: if a fill has no CTDW, it is calculated with MPMS 11.4.1 from the water temperatures, with its step and a note.",
            "Provador: se um enchimento não traz o CTDW, ele é calculado com a MPMS 11.4.1 a partir das temperaturas da água, com seu passo e uma nota.",
        ],
    },
    Item {
        version: "0.10.7",
        place: Where::Web,
        screen: None,
        text: [
            "La web se puede instalar en el teléfono o el computador como una app, y avisa si el navegador tiene JavaScript apagado.",
            "The web can be installed on your phone or computer like an app, and it tells you if the browser has JavaScript turned off.",
            "A web pode ser instalada no telefone ou no computador como um app, e avisa se o navegador está com o JavaScript desligado.",
        ],
    },
    Item {
        version: "0.10.7",
        place: Where::Both,
        screen: None,
        text: [
            "Al pie de cada calculadora, «Copiar enlace» copia una dirección que abre la misma pantalla con los mismos datos, y «Limpiar» borra los datos para escribir otro caso.",
            "At the bottom of each calculator, “Copy link” copies an address that opens the same screen with the same values, and “Clear” erases the values so you can enter another case.",
            "No rodapé de cada calculadora, «Copiar link» copia um endereço que abre a mesma tela com os mesmos dados, e «Limpar» apaga os dados para escrever outro caso.",
        ],
    },
    Item {
        version: "0.10.6",
        place: Where::Web,
        screen: None,
        text: [
            "La web funciona sin conexión: después de abrirla una vez, abre aunque no haya internet. Con conexión siempre carga la última versión.",
            "The web works offline: after opening it once, it opens even without internet. When online it always loads the latest version.",
            "A web funciona sem conexão: depois de abri-la uma vez, abre mesmo sem internet. Com conexão sempre carrega a última versão.",
        ],
    },
    Item {
        version: "0.10.5",
        place: Where::Web,
        screen: None,
        text: [
            "Probador, Estadística y Medición marina muestran los pasos del cálculo: la sección de la norma, los datos y cada resultado sin redondear, con «Copiar pasos» para pegarlos en Excel.",
            "Prover, Statistics and Marine show the calculation steps: the standard's section, the data and each unrounded result, with «Copy steps» to paste them into Excel.",
            "Provador, Estatística e Medição marítima mostram os passos do cálculo: a seção da norma, os dados e cada resultado sem arredondar, com «Copiar passos» para colar no Excel.",
        ],
    },
    Item {
        version: "0.10.4",
        place: Where::Web,
        screen: None,
        text: [
            "Mensajes más claros: cada error marca su campo, un dato que no se puede leer se distingue de uno vacío y casos sin sentido (agua fuera de 0 a 100 °C, etanol con una presión absurda, pared del probador más gruesa que el tubo) dan un error en lugar de un número. El Probador muestra el valor antes de redondear y la Densidad en línea pide la temperatura del medidor si solo escribes su presión. En teléfonos angostos las tablas se apilan en vez de achicar la letra.",
            "Clearer messages: each error marks its field, unreadable text is told apart from an empty field, and cases that make no sense (water outside 0 to 100 °C, ethanol at an absurd pressure, a prover wall thicker than the pipe) give an error instead of a number. The Prover shows the value before rounding and In-line density asks for the meter temperature if you only enter its pressure. On narrow phones the tables stack instead of shrinking the text.",
            "Mensagens mais claras: cada erro marca o seu campo, um dado ilegível se distingue de um vazio e casos sem sentido (água fora de 0 a 100 °C, etanol com pressão absurda, parede do provador mais grossa que o tubo) dão erro em vez de um número. O Provador mostra o valor antes de arredondar e a Densidade em linha pede a temperatura do medidor se você só informar a pressão. Em telefones estreitos as tabelas se empilham em vez de diminuir a letra.",
        ],
    },
    Item {
        version: "0.10.3",
        place: Where::Android,
        screen: None,
        text: [
            "Compartir en Gravedad API y VCF: el botón arma una imagen con los datos, el resultado, la norma y la fecha, y abre el menú de compartir del teléfono, por ejemplo para WhatsApp.",
            "Share in API Gravity and VCF: the button makes an image with the inputs, the result, the standard and the date, and opens the phone's share menu, for example for WhatsApp.",
            "Compartilhar em Gravidade API e VCF: o botão monta uma imagem com os dados, o resultado, a norma e a data, e abre o menu de compartilhar do telefone, por exemplo para o WhatsApp.",
        ],
    },
    Item {
        version: "0.10.1",
        place: Where::Web,
        screen: Some(Screen::Marine),
        text: [
            "Medición marina, cuña: los datos U, D y S ahora se llaman como en la norma (distancia del mamparo de popa al punto de sondeo, altura de referencia y sondeo observado). Antes estaban cruzados y el ejemplo A.3.1 daba 0,77 bbl en vez de 132,12.",
            "Marine, wedge: U, D and S are now named as in the standard (aft bulkhead to sounding point, reference height and observed sounding). They were crossed and example A.3.1 gave 0.77 bbl instead of 132.12.",
            "Medição marítima, cunha: U, D e S agora têm os nomes da norma (distância da antepara de ré ao ponto de sondagem, altura de referência e sondagem observada). Estavam trocados e o exemplo A.3.1 dava 0,77 bbl em vez de 132,12.",
        ],
    },
    Item {
        version: "0.10.1",
        place: Where::Web,
        screen: Some(Screen::Prover),
        text: [
            "Probador y Estadística: el BPV mira ida, vuelta y viaje redondo y pide 3 corridas; los límites con dos factores de medidor y la incertidumbre expandida ya no salen recortados ni en cero.",
            "Prover and Statistics: the BPV checks outbound, return and round trip and asks for 3 runs; limits with two meter factors and the expanded uncertainty no longer come out cut short or zero.",
            "Provador e Estatística: o BPV olha ida, volta e viagem redonda e pede 3 corridas; os limites com dois fatores do medidor e a incerteza expandida já não saem cortados nem em zero.",
        ],
    },
    Item {
        version: "0.10.1",
        place: Where::Both,
        screen: None,
        text: [
            "Un volumen como «10,000» muestra al lado cómo se leyó; al cambiar la base, la escala o °F/°C se borran los datos que cambian de unidad, y un enlace con un dato malo ya no calcula con otro valor.",
            "A volume like “10,000” shows how it was read; changing the base, the scale or °F/°C clears the values that change unit, and a link with a bad value no longer computes with another one.",
            "Um volume como «10,000» mostra ao lado como foi lido; ao mudar a base, a escala ou °F/°C apagam-se os dados que mudam de unidade, e um link com um dado ruim já não calcula com outro valor.",
        ],
    },
    Item {
        version: "0.10.1",
        place: Where::Web,
        screen: None,
        text: [
            "La web tiene ícono en la pestaña del navegador, y los desplegables de unidad, el encabezado de las tablas de Conversiones y la Ayuda se leen bien con lector de pantalla. El menú «Más» cabe en un teléfono horizontal.",
            "The web has a browser tab icon, and the unit drop-downs, the Conversions table headers and the Help read well with a screen reader. The “More” menu fits on a phone in landscape.",
            "A web tem ícone na aba do navegador, e os seletores de unidade, o cabeçalho das tabelas de Conversões e a Ajuda são bem lidos por leitores de tela. O menu «Mais» cabe num telefone na horizontal.",
        ],
    },
    Item {
        version: "0.10.0",
        place: Where::Web,
        screen: Some(Screen::Marine),
        text: [
            "Calculadora nueva, Medición marina: factor de experiencia del buque por el método primario y el de Dixon (MPMS 17.9) y cuña de OBQ y ROB (MPMS 17.4).",
            "New calculator, Marine: vessel experience factor by the primary and Dixon methods (MPMS 17.9) and the OBQ/ROB wedge (MPMS 17.4).",
            "Calculadora nova, Medição marítima: fator de experiência do navio pelo método primário e pelo de Dixon (MPMS 17.9) e cunha de OBQ e ROB (MPMS 17.4).",
        ],
    },
    Item {
        version: "0.10.0",
        place: Where::Web,
        screen: Some(Screen::Stats),
        text: [
            "Calculadora nueva, Estadística: límites de control de los factores de medidor (MPMS 13.2) e incertidumbre estándar, combinada y expandida (MPMS 13.3).",
            "New calculator, Statistics: control limits for meter factors (MPMS 13.2) and standard, combined and expanded uncertainty (MPMS 13.3).",
            "Calculadora nova, Estatística: limites de controle dos fatores do medidor (MPMS 13.2) e incerteza padrão, combinada e expandida (MPMS 13.3).",
        ],
    },
    Item {
        version: "0.10.0",
        place: Where::Web,
        screen: Some(Screen::Prover),
        text: [
            "Calculadora nueva, Probador: volumen base de un probador por extracción de agua (MPMS 12.2.4), con cada llenado, la pasada, la repetibilidad y el BPV.",
            "New calculator, Prover: base prover volume by waterdraw (MPMS 12.2.4), with each fill, the pass, repeatability and the BPV.",
            "Calculadora nova, Provador: volume base de um provador por extração de água (MPMS 12.2.4), com cada enchimento, a passagem, a repetibilidade e o BPV.",
        ],
    },
    Item {
        version: "0.9.3",
        place: Where::Web,
        screen: None,
        text: [
            "En pantalla ancha quedan a la vista Gravedad API, VCF y Densidad en línea, más la calculadora abierta; las demás están en el botón «Más».",
            "On wide screens API Gravity, VCF and In-line density stay in view, plus the open calculator; the others are under the «More» button.",
            "Em tela larga ficam à vista Gravidade API, VCF e Densidade em linha, mais a calculadora aberta; as outras estão no botão «Mais».",
        ],
    },
    Item {
        version: "0.9.2",
        place: Where::Web,
        screen: Some(Screen::Meter),
        text: [
            "Medidor: prueba del medidor con probador (interno, de desplazador cautivo, de doble pared o de tanque) o con medidor maestro, factor compuesto (CMF), medidor compensado y densidad de hidrómetro en el tiquete.",
            "Meter: meter proving with a prover (internal detectors, captive displacer, double wall or tank) or a master meter, composite meter factor (CMF), compensated meters and hydrometer density on the ticket.",
            "Medidor: prova do medidor com provador (interno, de deslocador cativo, de parede dupla ou de tanque) ou com medidor mestre, fator composto (CMF), medidor compensado e densidade de densímetro no tíquete.",
        ],
    },
    Item {
        version: "0.9.2",
        place: Where::Both,
        screen: None,
        text: [
            "Cuando un dato sale del rango de la norma, el aviso dice qué límite se pasó y en qué sección está.",
            "When a value is outside the standard's range, the message says which limit was exceeded and in which section.",
            "Quando um dado sai da faixa da norma, o aviso diz qual limite foi ultrapassado e em que seção está.",
        ],
    },
    Item {
        version: "0.9.1",
        place: Where::Both,
        screen: Some(Screen::Api),
        text: [
            "Gravedad API: en Correcciones, la referencia de la escala del hidrómetro cuando no es la de la base (ASTM D1298, Ec. 10).",
            "API gravity: under Corrections, the hydrometer scale reference when it is not the base one (ASTM D1298, Eq. 10).",
            "Gravidade API: em Correções, a referência da escala do densímetro quando não é a da base (ASTM D1298, Eq. 10).",
        ],
    },
    Item {
        version: "0.9.1",
        place: Where::Web,
        screen: Some(Screen::Line),
        text: [
            "Densidad en línea: el reporte de ASTM D4052 con cuatro cifras significativas.",
            "Line density: the ASTM D4052 report with four significant figures.",
            "Densidade em linha: o relatório da ASTM D4052 com quatro algarismos significativos.",
        ],
    },
    Item {
        version: "0.9.0",
        place: Where::Web,
        screen: Some(Screen::Meter),
        text: [
            "Nueva calculadora Medidor: el tiquete de un medidor con MPMS 12.2 y la repetibilidad de la prueba.",
            "New Meter calculator: a meter ticket with MPMS 12.2 and the proving repeatability.",
            "Nova calculadora Medidor: o tíquete de um medidor com a MPMS 12.2 e a repetibilidade da prova.",
        ],
    },
    Item {
        version: "0.8.6",
        place: Where::Web,
        screen: Some(Screen::Tank),
        text: [
            "Tanque: ahora también la cisterna de un buque, con la corrección de trimado o escora, y el ajuste del techo flotante desde la °API de referencia de la tabla.",
            "Tank: now also a vessel cargo tank, with the trim or list correction, and the floating roof adjustment from the table's reference API gravity.",
            "Tanque: agora também o tanque de carga de um navio, com a correção de trim ou banda, e o ajuste do teto flutuante pela °API de referência da tabela.",
        ],
    },
    Item {
        version: "0.8.5",
        place: Where::Both,
        screen: None,
        text: [
            "La Ayuda muestra lo nuevo de cada versión.",
            "Help now shows what is new in each version.",
            "A Ajuda mostra o que há de novo em cada versão.",
        ],
    },
    Item {
        version: "0.8.4",
        place: Where::Both,
        screen: Some(Screen::Api),
        text: [
            "Gravedad API: el botón «Calcular VCF con este resultado» va después de los datos del resultado.",
            "API gravity: the «Calculate VCF with this result» button now comes after the result details.",
            "Gravidade API: o botão «Calcular VCF com este resultado» fica depois dos dados do resultado.",
        ],
    },
    Item {
        version: "0.8.3",
        place: Where::Both,
        screen: Some(Screen::Api),
        text: [
            "Pantallas más compactas en el teléfono: en Gravedad API ves la lectura y el resultado sin bajar. La barra del resultado se abre para mostrar también la densidad relativa 60/60 °F.",
            "More compact screens on phones: in API gravity you see the reading and the result without scrolling. The result bar opens to show the relative density 60/60 °F too.",
            "Telas mais compactas no celular: em Gravidade API você vê a leitura e o resultado sem rolar. A barra do resultado se abre para mostrar também a densidade relativa 60/60 °F.",
        ],
    },
    Item {
        version: "0.8.2",
        place: Where::Android,
        screen: None,
        text: [
            "La app empieza con Gravedad API y Volumen (VCF). Las demás calculadoras llegarán pronto.",
            "The app starts with API gravity and Volume (VCF). The other calculators are coming soon.",
            "O app começa com Gravidade API e Volume (VCF). As outras calculadoras chegam em breve.",
        ],
    },
    Item {
        version: "0.8.1",
        place: Where::Web,
        screen: None,
        text: [
            "Lo que escribes se conserva si recargas la página, y mientras la calculadora carga ves su forma.",
            "What you type is kept if you reload the page, and you see the calculator's outline while it loads.",
            "O que você digita é mantido ao recarregar a página, e você vê o contorno da calculadora enquanto ela carrega.",
        ],
    },
    Item {
        version: "0.8.0",
        place: Where::Both,
        screen: Some(Screen::Fluids),
        text: [
            "Nueva calculadora Agua y etanol: agua (MPMS 11.4.1), etanol combustible (11.3.3) y mezclas de gasolina y etanol (11.3.4).",
            "New Water and ethanol calculator: water (MPMS 11.4.1), fuel ethanol (11.3.3) and gasoline-ethanol blends (11.3.4).",
            "Nova calculadora Água e etanol: água (MPMS 11.4.1), etanol combustível (11.3.3) e misturas de gasolina e etanol (11.3.4).",
        ],
    },
    Item {
        version: "0.7.0",
        place: Where::Both,
        screen: Some(Screen::Tank),
        text: [
            "Nueva calculadora Tanque: tanque en tierra con MPMS 12.1.1.",
            "New Tank calculator: shore tanks with MPMS 12.1.1.",
            "Nova calculadora Tanque: tanque em terra com MPMS 12.1.1.",
        ],
    },
];

/// Novedades que aplican a esta versión de la app (web o Android), las más recientes primero.
/// En Android no se anuncia nada de una calculadora que todavía no está activa.
pub fn for_app(lang: Lang, android: bool) -> Vec<(&'static str, &'static str)> {
    let i = match lang {
        Lang::Es => 0,
        Lang::En => 1,
        Lang::Pt => 2,
    };
    ITEMS
        .iter()
        .filter(|it| match it.place {
            Where::Both => true,
            Where::Web => !android,
            Where::Android => android,
        })
        .filter(|it| it.screen.is_none_or(|s| s.active_on(android)))
        .take(SHOWN)
        .map(|it| (it.version, it.text[i]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_shows_web_news_and_not_android_only() {
        let web = for_app(Lang::Es, false);
        assert_eq!(web.len(), SHOWN);
        let newest = ITEMS.iter().find(|it| it.place != Where::Android).unwrap();
        assert_eq!(web[0].0, newest.version);
        // Lo de solo Android (como la 0.8.2) no sale en la web, y van de la más nueva a la más
        // vieja.
        assert!(web.iter().all(|(v, _)| *v != "0.8.2"));
        let num = |v: &str| {
            v.split('.')
                .map(|x| x.parse::<u32>().unwrap())
                .collect::<Vec<_>>()
        };
        assert!(web.windows(2).all(|w| num(w[0].0) >= num(w[1].0)));
    }

    #[test]
    fn android_never_announces_an_inactive_calculator() {
        for lang in [Lang::Es, Lang::En, Lang::Pt] {
            let app = for_app(lang, true);
            assert_eq!(app.len(), SHOWN);
            assert!(
                app.iter()
                    .all(|(v, _)| !["0.9.0", "0.8.6", "0.8.1", "0.8.0", "0.7.0"].contains(v))
            );
        }
    }

    #[test]
    fn every_item_has_three_languages_and_a_version() {
        for it in ITEMS {
            assert!(!it.version.is_empty());
            assert!(it.text.iter().all(|t| !t.trim().is_empty()));
        }
    }

    /// La versión más reciente de las novedades no puede pasar a la de la app.
    #[test]
    fn newest_item_is_not_ahead_of_the_app() {
        let v = |s: &str| -> Vec<u32> { s.split('.').map(|x| x.parse().unwrap()).collect() };
        assert!(v(ITEMS[0].version) <= v(env!("CARGO_PKG_VERSION")));
    }
}
