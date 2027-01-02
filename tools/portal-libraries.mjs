import fs from 'node:fs';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {fileURLToPath} from 'node:url';
// Translated descriptions match the actual exported functions; signatures are
// generated from the .infy files rather than copied into documentation.
const order=['en','uz','ru','zh','es','hi','ar','fr','pt','de'];
const rows={
anchorx:"Alignment|Tekislash|center · end_at|center · end_at|center · end_at|center · end_at|center · end_at|center · end_at|center · end_at|center · end_at",
aspectx:"Aspect ratio|Tomonlar nisbati|height · width|height · width|height · width|height · width|height · width|height · width|height · width|height · width",
paddingx:"Insets|Ichki oraliqlar|inner · outer|inner · outer|inner · outer|inner · outer|inner · outer|inner · outer|inner · outer|inner · outer",
breakpointx:"Screen sizes|Ekran o‘lchamlari|compact · wide|compact · wide|compact · wide|compact · wide|compact · wide|compact · wide|compact · wide|compact · wide",
dpix:"Display scaling|Ekran masshtabi|pixels · logical|pixels · logical|pixels · logical|pixels · logical|pixels · logical|pixels · logical|pixels · logical|pixels · logical",
easingx:"Animation curves|Animatsiya egri chiziqlari|out_quad · out_cubic|out_quad · out_cubic|out_quad · out_cubic|out_quad · out_cubic|out_quad · out_cubic|out_quad · out_cubic|out_quad · out_cubic|out_quad · out_cubic",
bezierx:"Bezier curves|Beze egri chiziqlari|quadratic · tangent|quadratic · tangent|quadratic · tangent|quadratic · tangent|quadratic · tangent|quadratic · tangent|quadratic · tangent|quadratic · tangent",
springx:"Damped motion|So‘nuvchi harakat|damped · period|damped · period|damped · period|damped · period|damped · period|damped · period|damped · period|damped · period",
timelinex:"Frames|Kadrlar|seconds · frame|seconds · frame|seconds · frame|seconds · frame|seconds · frame|seconds · frame|seconds · frame|seconds · frame",
scrollx:"Scroll bounds|Aylantirish chegarasi|max_offset · clamp|max_offset · clamp|max_offset · clamp|max_offset · clamp|max_offset · clamp|max_offset · clamp|max_offset · clamp|max_offset · clamp",
pagex:"Pagination|Sahifalash|pages · offset|pages · offset|pages · offset|pages · offset|pages · offset|pages · offset|pages · offset|pages · offset",
tilex:"Tile coordinates|Katak koordinatalari|column · row|column · row|column · row|column · row|column · row|column · row|column · row|column · row",
hitx:"Pointer tests|Kursor joylashuvi|in_circle · in_axis|in_circle · in_axis|in_circle · in_axis|in_circle · in_axis|in_circle · in_axis|in_circle · in_axis|in_circle · in_axis|in_circle · in_axis",
zoomx:"Viewport zoom|Masshtab|screen · world|screen · world|screen · world|screen · world|screen · world|screen · world|screen · world|screen · world",
snapx:"Grid snapping|To‘rga moslash|nearest · lower|nearest · lower|nearest · lower|nearest · lower|nearest · lower|nearest · lower|nearest · lower|nearest · lower",
alphax:"Opacity|Shaffoflik|over · mix|over · mix|over · mix|over · mix|over · mix|over · mix|over · mix|over · mix",
contrastx:"Contrast|Kontrast|ratio · black_ratio|ratio · black_ratio|ratio · black_ratio|ratio · black_ratio|ratio · black_ratio|ratio · black_ratio|ratio · black_ratio|ratio · black_ratio",
fontx:"Typography|Matn o‘lchami|line_height · points|line_height · points|line_height · points|line_height · points|line_height · points|line_height · points|line_height · points|line_height · points",
badgex:"Status badges|Holat belgilari|count · visible|count · visible|count · visible|count · visible|count · visible|count · visible|count · visible|count · visible",
captionx:"Text labels|Matn yorliqlari|pair · progress|pair · progress|pair · progress|pair · progress|pair · progress|pair · progress|pair · progress|pair · progress",
searchx:"Text search|Matn qidiruvi|matches · starts|matches · starts|matches · starts|matches · starts|matches · starts|matches · starts|matches · starts|matches · starts",
slugx:"URL labels|URL nomlari|slug · segment|slug · segment|slug · segment|slug · segment|slug · segment|slug · segment|slug · segment|slug · segment",
formatx:"Number labels|Sonli yorliqlar|percent · px|percent · px|percent · px|percent · px|percent · px|percent · px|percent · px|percent · px",
durationx:"Duration|Davomiylik|minutes · seconds|minutes · seconds|minutes · seconds|minutes · seconds|minutes · seconds|minutes · seconds|minutes · seconds|minutes · seconds",
clockx:"Clock hands|Soat millari|minute_angle · hour_angle|minute_angle · hour_angle|minute_angle · hour_angle|minute_angle · hour_angle|minute_angle · hour_angle|minute_angle · hour_angle|minute_angle · hour_angle|minute_angle · hour_angle",
temperaturex:"Temperature|Harorat|to_kelvin · to_celsius|to_kelvin · to_celsius|to_kelvin · to_celsius|to_kelvin · to_celsius|to_kelvin · to_celsius|to_kelvin · to_celsius|to_kelvin · to_celsius|to_kelvin · to_celsius",
speedx:"Speed|Tezlik|mph_to_kmh · kmh_to_mph|mph_to_kmh · kmh_to_mph|mph_to_kmh · kmh_to_mph|mph_to_kmh · kmh_to_mph|mph_to_kmh · kmh_to_mph|mph_to_kmh · kmh_to_mph|mph_to_kmh · kmh_to_mph|mph_to_kmh · kmh_to_mph",
sizex:"Storage sizes|Fayl hajmi|mib · kib|mib · kib|mib · kib|mib · kib|mib · kib|mib · kib|mib · kib|mib · kib",
ringx:"Circular indices|Aylanma indekslar|next · previous|next · previous|next · previous|next · previous|next · previous|next · previous|next · previous|next · previous",
chartx:"Plot coordinates|Grafik koordinatalari|y · bar|y · bar|y · bar|y · bar|y · bar|y · bar|y · bar|y · bar",
algox:'Integer algorithms, GCD, powers, primes and Fibonacci|Butun son algoritmlari, EKUB, daraja, tub son va Fibonachchi|НОД, степени, простые числа и Фибоначчи|整数算法、最大公约数、幂、素数和斐波那契|Algoritmos enteros, MCD, potencias, primos y Fibonacci|पूर्णांक एल्गोरिदम, GCD, घात, अभाज्य और फ़िबोनाची|خوارزميات الأعداد وGCD والأسس والأعداد الأولية وفيبوناتشي|Algorithmes entiers, PGCD, puissances, nombres premiers et Fibonacci|Algoritmos inteiros, MDC, potências, primos e Fibonacci|Ganzzahlalgorithmen, GGT, Potenzen, Primzahlen und Fibonacci',
anglesx:'Angle conversions, wrapping and shortest difference|Burchak o‘girish, normallash va eng qisqa farq|Преобразование и нормализация углов|角度转换、环绕和最短角差|Conversión, ajuste y diferencia angular|कोण रूपांतरण और न्यूनतम अंतर|تحويل الزوايا وتطبيعها وأقصر فرق|Conversion, normalisation et différence angulaire|Conversão, normalização e diferença angular|Winkelumrechnung, Normierung und kürzeste Differenz',
budgetx:'Remaining budget, limits and KiB conversion|Qolgan limit, chegaralar va KiB o‘girish|Остаток бюджета, пределы и КиБ|预算余量、上限和 KiB 转换|Presupuesto restante, límites y KiB|शेष बजट, सीमाएँ और KiB रूपांतरण|الميزانية المتبقية والحدود وتحويل KiB|Budget restant, limites et Kio|Orçamento restante, limites e KiB|Restbudget, Grenzen und KiB-Umrechnung',
buildx:'Build progress, version comparison and batch sizing|Build jarayoni, versiya solishtirish va paket hajmi|Прогресс сборки, версии и размер пакета|构建进度、版本比较和批量大小|Progreso de compilación, versiones y lotes|बिल्ड प्रगति, संस्करण तुलना और बैच आकार|تقدم البناء ومقارنة الإصدارات وأحجام الدفعات|Progression, versions et taille des lots|Progresso de build, versões e lotes|Build-Fortschritt, Versionsvergleich und Batchgröße',
colorx:'Color channels, luminance, blending and contrast|Rang kanallari, yorqinlik, aralashtirish va kontrast|Каналы цвета, яркость, смешивание и контраст|颜色通道、亮度、混合和对比度|Canales, luminancia, mezcla y contraste|रंग चैनल, चमक, मिश्रण और कंट्रास्ट|قنوات الألوان والسطوع والمزج والتباين|Canaux, luminance, mélange et contraste|Canais, luminância, mistura e contraste|Farbkanäle, Luminanz, Mischung und Kontrast',
combinx:'Factorials, combinations and permutations|Faktorial, kombinatsiya va permutatsiya|Факториалы, сочетания и перестановки|阶乘、组合和排列|Factoriales, combinaciones y permutaciones|फ़ैक्टोरियल, संयोजन और क्रमचय|المضروب والتوافيق والتباديل|Factorielles, combinaisons et permutations|Fatoriais, combinações e permutações|Fakultäten, Kombinationen und Permutationen',
decimalx:'Percentage, average and minor-unit helpers|Foiz, o‘rtacha va kichik birliklar|Проценты, среднее и младшие единицы|百分比、平均值和最小单位|Porcentajes, promedio y unidades menores|प्रतिशत, औसत और छोटी इकाइयाँ|النسب والمتوسط والوحدات الصغرى|Pourcentages, moyenne et unités mineures|Percentuais, média e unidades menores|Prozente, Mittelwert und Untereinheiten',
geometryx:'Point containment, overlap area and fit scaling|Nuqta ichkaridaligi, kesishish maydoni va sig‘dirish|Попадание точки, пересечение и масштаб|点包含、重叠面积和适配缩放|Contención, solapamiento y escala|बिंदु समावेश, ओवरलैप और स्केल|احتواء النقطة والتداخل والقياس|Inclusion, intersection et mise à l’échelle|Contenção, sobreposição e escala|Punkteinschluss, Überlappung und Skalierung',
geomx:'Rectangle, circle, triangle areas and 3D distance|To‘rtburchak, doira, uchburchak maydoni va 3D masofa|Площади фигур и расстояние 3D|矩形、圆、三角形面积和三维距离|Áreas geométricas y distancia 3D|क्षेत्रफल और 3D दूरी|مساحات الأشكال والمسافة ثلاثية الأبعاد|Aires géométriques et distance 3D|Áreas geométricas e distância 3D|Flächen und 3D-Abstand',
integerx:'GCD, LCM, parity and bounded integers|EKUB, EKUK, juftlik va chegaralash|НОД, НОК, чётность и ограничение|最大公约数、最小公倍数、奇偶和限幅|MCD, MCM, paridad y límites|GCD, LCM, समता और सीमाएँ|القاسم والمضاعف والتكافؤ والحدود|PGCD, PPCM, parité et bornes|MDC, MMC, paridade e limites|GGT, KGV, Parität und Grenzen',
interpx:'Linear interpolation, smoothstep and remapping|Chiziqli interpolatsiya, smoothstep va qayta xaritalash|Интерполяция, smoothstep и remap|线性插值、平滑步进和重映射|Interpolación, smoothstep y remapeo|रेखीय इंटरपोलेशन, smoothstep और remap|استيفاء خطي وتنعيم وإعادة تعيين|Interpolation, smoothstep et remappage|Interpolação, smoothstep e remapeamento|Lineare Interpolation, Smoothstep und Remapping',
layoutx:'Grid columns, rows and cell width|Grid ustunlari, qatorlar va katak eni|Столбцы, строки и ширина ячейки|网格列、行和单元格宽度|Columnas, filas y ancho de celda|ग्रिड कॉलम, पंक्तियाँ और चौड़ाई|أعمدة وصفوف وعرض الخلية|Colonnes, lignes et largeur des cellules|Colunas, linhas e largura de célula|Rasterspalten, Zeilen und Zellbreite',
logx:'Log level names, filtering and formatting|Log darajalari, filtrlash va formatlash|Уровни логов, фильтрация и формат|日志级别、过滤和格式化|Niveles, filtrado y formato de logs|लॉग स्तर, फ़िल्टर और फ़ॉर्मेट|مستويات السجل والتصفية والتنسيق|Niveaux, filtrage et format des journaux|Níveis, filtro e formato de logs|Log-Level, Filterung und Formatierung',
mathx:'2D distance, sigmoid, midpoint and temperature|2D masofa, sigmoid, o‘rta nuqta va harorat|Расстояние 2D, сигмоида, середина и температура|二维距离、Sigmoid、中点和温度|Distancia 2D, sigmoide, punto medio y temperatura|2D दूरी, सिग्मॉइड, मध्यबिंदु और तापमान|مسافة ثنائية وسيغمويد ومنتصف وحرارة|Distance 2D, sigmoïde, milieu et température|Distância 2D, sigmoide, ponto médio e temperatura|2D-Abstand, Sigmoid, Mittelpunkt und Temperatur',
metricx:'Precision, recall, F1 and accuracy|Precision, recall, F1 va accuracy metrikalari|Точность, полнота, F1 и accuracy|精确率、召回率、F1 和准确率|Precisión, recall, F1 y exactitud|प्रिसीजन, रिकॉल, F1 और एक्युरेसी|الدقة والاستدعاء وF1 والصحة|Précision, rappel, F1 et exactitude|Precisão, recall, F1 e acurácia|Präzision, Recall, F1 und Genauigkeit',
motionx:'Velocity, free fall, circular speed and angular acceleration|Tezlik, erkin tushish, aylana tezligi va burchak tezlanishi|Скорость, падение, круговое движение и угловое ускорение|速度、自由落体、圆周速度和角加速度|Velocidad, caída libre y aceleración angular|वेग, मुक्त पतन और कोणीय त्वरण|السرعة والسقوط الحر والحركة الدائرية والتسارع الزاوي|Vitesse, chute libre et accélération angulaire|Velocidade, queda livre e aceleração angular|Geschwindigkeit, freier Fall und Winkelbeschleunigung',
physicsx:'Kinetic energy, momentum, displacement and spring energy|Kinetik energiya, impuls, siljish va prujina energiyasi|Кинетическая энергия, импульс, перемещение и пружина|动能、动量、位移和弹簧能|Energía cinética, momento, desplazamiento y resorte|गतिज ऊर्जा, संवेग, विस्थापन और स्प्रिंग|الطاقة الحركية والزخم والإزاحة وطاقة النابض|Énergie cinétique, quantité de mouvement et ressort|Energia cinética, momento, deslocamento e mola|Kinetische Energie, Impuls, Weg und Federenergie',
probx:'Odds, Bernoulli variance, union and conditional probability|Odds, Bernulli dispersiyasi, birlashma va shartli ehtimol|Шансы, дисперсия Бернулли и условная вероятность|赔率、伯努利方差、并集和条件概率|Odds, varianza Bernoulli, unión y condicional|ऑड्स, बर्नूली विचरण, संघ और सशर्त प्रायिकता|الأرجحية وتباين برنولي والاتحاد والاحتمال الشرطي|Cotes, variance Bernoulli, union et probabilité conditionnelle|Odds, variância Bernoulli, união e condicional|Chancen, Bernoulli-Varianz, Vereinigung und bedingte Wahrscheinlichkeit',
rangesx:'Range containment, intersection, clamp and normalization|Diapazon, kesishish, chegaralash va normallash|Диапазоны, пересечение, ограничение и нормализация|范围包含、交集、限幅和归一化|Rangos, intersección, límites y normalización|रेंज, इंटरसेक्शन, क्लैम्प और नॉर्मलाइज़ेशन|النطاق والتقاطع والحد والتطبيع|Intervalles, intersection, bornage et normalisation|Faixas, interseção, limites e normalização|Bereiche, Schnitt, Begrenzung und Normierung',
scalex:'Linear percentage scales and decibel conversions|Chiziqli foiz shkalasi va detsibel o‘girish|Линейные проценты и децибелы|线性百分比和分贝转换|Escalas porcentuales y decibelios|रेखीय प्रतिशत और डेसिबल|المقاييس النسبية وتحويل الديسيبل|Échelles de pourcentage et décibels|Escalas percentuais e decibéis|Lineare Prozentskalen und Dezibel',
seriesx:'Arithmetic and geometric series|Arifmetik va geometrik progressiyalar|Арифметические и геометрические ряды|等差与等比数列|Series aritméticas y geométricas|अंकगणितीय और ज्यामितीय श्रेणियाँ|متتاليات حسابية وهندسية|Suites arithmétiques et géométriques|Séries aritméticas e geométricas|Arithmetische und geometrische Reihen',
statsx:'Standard error, Z-score, cosine similarity and RMSE|Standart xato, Z-score, kosinus o‘xshashlik va RMSE|Стандартная ошибка, Z-score, косинус и RMSE|标准误差、Z 分数、余弦相似度和 RMSE|Error estándar, Z-score, coseno y RMSE|मानक त्रुटि, Z-score, कोसाइन और RMSE|الخطأ المعياري وZ والتشابه وRMSE|Erreur standard, Z-score, cosinus et RMSE|Erro padrão, Z-score, cosseno e RMSE|Standardfehler, Z-Score, Kosinusähnlichkeit und RMSE',
textx:'Text normalization, wrapping and string checks|Matn normallash, o‘rash va satr tekshiruvi|Нормализация, обрамление и проверки строк|文本规范化、包围和字符串检查|Normalización, envoltura y comprobación de cadenas|टेक्स्ट नॉर्मलाइज़ेशन और स्ट्रिंग जाँच|تطبيع النص والإحاطة وفحص السلاسل|Normalisation, encadrement et contrôles de texte|Normalização, envolvimento e verificação de strings|Textnormierung, Umrahmung und Stringprüfungen',
timex:'Time units, clock fields and calendar helpers|Vaqt birliklari, soat va kalendar yordamchilari|Единицы времени, часы и календарь|时间单位、时钟字段和日历|Unidades de tiempo, reloj y calendario|समय इकाइयाँ, घड़ी और कैलेंडर|وحدات الوقت والساعة والتقويم|Unités de temps, horloge et calendrier|Unidades de tempo, relógio e calendário|Zeiteinheiten, Uhr und Kalender',
unitsx:'Distance and temperature conversions|Masofa va harorat birliklarini o‘girish|Преобразование расстояний и температур|距离与温度单位转换|Conversión de distancia y temperatura|दूरी और तापमान रूपांतरण|تحويل المسافة والحرارة|Conversion de distance et température|Conversão de distância e temperatura|Strecken- und Temperaturumrechnung',
validatex:'Required, nonempty and bounded input validation|Majburiy, bo‘sh bo‘lmagan va chegarali kiritish tekshiruvi|Проверка обязательности, непустоты и границ|必填、非空和范围验证|Validación de requisitos, no vacío y límites|आवश्यक, गैर-रिक्त और सीमा सत्यापन|التحقق من المدخلات المطلوبة وغير الفارغة والمحدودة|Validation obligatoire, non vide et bornée|Validação obrigatória, não vazia e limitada|Pflichtfeld-, Leer- und Grenzprüfung',
vec2x:'2D dot/cross products, distance and rotation|2D skalyar/vektor ko‘paytma, masofa va burish|Скалярное/векторное произведение 2D, дистанция и поворот|二维点积、叉积、距离与旋转|Producto escalar/vectorial 2D, distancia y rotación|2D डॉट/क्रॉस गुणन, दूरी और घुमाव|ضرب نقطي ومتجهي ثنائي ومسافة ودوران|Produit scalaire/vectoriel 2D, distance et rotation|Produto escalar/vetorial 2D, distância e rotação|2D-Skalar-/Kreuzprodukt, Abstand und Rotation',
vectorx:'Vector norms, Euclidean distance and projection|Vektor normasi, Evklid masofasi va proyeksiya|Нормы вектора, евклидово расстояние и проекция|向量范数、欧氏距离和投影|Normas vectoriales, distancia euclídea y proyección|वेक्टर नॉर्म, यूक्लिड दूरी और प्रोजेक्शन|معايير المتجه والمسافة الإقليدية والإسقاط|Normes vectorielles, distance euclidienne et projection|Normas vetoriais, distância euclidiana e projeção|Vektornormen, euklidischer Abstand und Projektion'
};
export function libraryCatalog(root){
 return fs.readdirSync(path.join(root,'packages'),{withFileTypes:true}).filter(x=>x.isDirectory()&&fs.existsSync(path.join(root,'packages',x.name,'src/lib.infy'))).map(({name})=>{
  const dir=path.join(root,'packages',name);
  const source=fs.readFileSync(path.join(dir,'src/lib.infy'),'utf8');
  const manifest=fs.readFileSync(path.join(dir,'inf.toml'),'utf8');
  const version=manifest.match(/^version\s*=\s*"([^"]+)"/m)?.[1];
  const signatures=Array.from(source.matchAll(/^fn\s+([^\n{]+)\s*\{/gm),m=>'fn '+m[1].trim());
  const desc=rows[name]?.split('|');
  if(!version||!signatures.length||desc?.length!==order.length)throw Error('Missing library metadata or translation: '+name);
  return {name,version,description:Object.fromEntries(order.map((id,i)=>[id,desc[i]])),signatures,source:'packages/'+name+'/src/lib.infy'};
 }).sort((a,b)=>a.name.localeCompare(b.name,'en'));
}

const hash=value=>createHash('sha256').update(value).digest('hex');
const packageBase='https://kbrdevuz.github.io/infinite/packages/';

// The CLI pins the checked-in registries. Site generation verifies those
// bytes and never blesses new sources or rewrites a previously pinned hash.
export function packageRegistries(root){
 const read=relative=>fs.readFileSync(path.join(root,relative),'utf8').replaceAll('\r\n','\n');
 const seen=new Set();
 function leaf(name,manifest,source){
  const version=manifest.match(/^version = "(\d+\.\d+\.\d+)"$/m)?.[1];
  if(!version||!/^[a-z][a-z0-9_]*$/.test(name)||seen.has(name)||
     !manifest.includes('name = "'+name+'"\n')||!manifest.includes('kind = "lib"\n')||
     !manifest.includes('entry = "src/lib.infy"\n')||
     ![manifest,source].every(text=>text===text.trimEnd()+'\n')||
     (name!=='uilibx'&&!source.startsWith('// '+name+' v'+version+'\n'))){
   throw Error('Invalid package metadata or version: '+name);
  }
  seen.add(name);
  const dir=name+'/'+version+'/';
  const row=[name,version,packageBase+dir.slice(0,-1),hash(manifest),hash(source)].join('\t');
  return {name,version,dir,manifest,source,row};
 }
 function registry(file,entries){
  entries.sort((a,b)=>a.name<b.name?-1:a.name>b.name?1:0);
  const body='INFINITE-REGISTRY 1\n'+entries.map(x=>x.row+'\n').join('');
  return {file,entries,body,digest:hash(body)};
 }
 const packages=libraryCatalog(root).map(({name,source})=>leaf(name,read('packages/'+name+'/inf.toml'),read(source)));
 const extensions=fs.readdirSync(path.join(root,'stdlib')).filter(file=>file.endsWith('.infy')).map(file=>{
  const source=read('stdlib/'+file);
  const name='ext_'+file.slice(0,-5);
  const version=source.match(/^\/\/ ext_\w+ v(\d+\.\d+\.\d+)\n/)?.[1];
  const manifest='[package]\nname = "'+name+'"\nversion = "'+version+'"\nkind = "lib"\nentry = "src/lib.infy"\n';
  return leaf(name,manifest,source);
 });
 extensions.push(leaf('uilibx',read('uilibs/native-kit/inf.toml'),read('uilibs/native-kit/src/lib.infy')));
 return [registry('index.tsv',packages),registry('stdlib.tsv',extensions)];
}

export function publishPackages(root,set,full){
 const registries=packageRegistries(root);
 for(const {file,entries,body,digest} of registries){
  const trusted=fs.readFileSync(path.join(root,'registry',file),'utf8').replaceAll('\r\n','\n');
  if(trusted!==body)throw Error('Stale registry/'+file+' — review versions and refresh the package pins');
  if(!full)continue;
  set('page/packages/'+file,body);
  set('page/packages/'+file+'.sha256',digest+'  '+file+'\n');
  for(const {dir,manifest,source} of entries){
   set('page/packages/'+dir+'inf.toml',manifest);
   set('page/packages/'+dir+'src/lib.infy',source);
  }
 }
 return registries;
}

// Explicit maintainer action. Never permit reusing an existing release version
// for modified bytes. A corrected manifest or source needs a new version.
if(process.argv[1]&&path.resolve(process.argv[1])===fileURLToPath(import.meta.url)&&process.argv[2]==='--refresh'){
 const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
 const dir=path.join(root,'registry');
 const registries=packageRegistries(root);
 for(const {file,entries} of registries){
  const target=path.join(dir,file);
  if(!fs.existsSync(target))continue;
  const rows=new Map(fs.readFileSync(target,'utf8').split(/\r?\n/).slice(1).map(row=>[row.split('\t').slice(0,2).join('\t'),row]));
  for(const {name,version,row} of entries){
   const previous=rows.get(name+'\t'+version);
   if(previous&&previous!==row)throw Error('Bump version for '+name);
  }
 }
 fs.mkdirSync(dir,{recursive:true});
 for(const {file,body} of registries)fs.writeFileSync(path.join(dir,file),body);
}
