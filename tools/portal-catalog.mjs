// Canonical UI component routes. Each interactive sample belongs to exactly one category.
// Stable old downloadable samples are retained as compatibility files, not duplicate cards.
export const catalogCategories=[
 {slug:'buttons',icon:'uilibs',keys:['buttonVariants','buttonGroup','iconButtons','fabs','fabMenu','segmentedButtons','splitButtons']},
 {slug:'chips',icon:'check',keys:['chips']},
 {slug:'forms',icon:'tools',keys:['select','checks','forms','advancedForms','fileStatus','searchBox']},
 {slug:'pickers',icon:'installation',keys:['datetime','color']},
 {slug:'sliders',icon:'tools',keys:['sliders']},
 {slug:'navigation',icon:'menu',keys:['navigationBar','navigationRail','navigationDrawer','appBars','toolbars','navigation','tree']},
 {slug:'menus',icon:'menu',keys:['menus']},
 {slug:'cards',icon:'uilibs',keys:['cards','carousel']},
 {slug:'dialogs',icon:'applications',keys:['dialogs','bottomSheet','sideSheet']},
 {slug:'feedback',icon:'check',keys:['badgeVariants','snackbar','tooltips','clock','workflow']},
 {slug:'loading',icon:'reset',keys:['loadingStyles']},
 {slug:'animations',icon:'reset',keys:['animations']},
 {slug:'media',icon:'applications',keys:['frames','media']},
 {slug:'typography',icon:'docs',keys:['typography','table','lists','scroll']},
 {slug:'chat',icon:'applications',keys:['chat']},
 {slug:'legacy',icon:'docs',keys:['legacyText','legacyRuby','legacyPre','legacyLayout','legacyActions','legacyEmbeds','legacyMedia','legacyGraphics']},
 {slug:'resources',icon:'downloads',keys:[]}
];
export const sampleAliases={buttons:'buttonVariants',range:'sliders',dateTimePicker:'datetime',loading:'loadingStyles',dialog:'dialogs',toast:'clock'};
const labels={
 en:['Buttons','Chips','Forms and inputs','Date, time and color','Sliders and progress','Navigation','Menus','Cards and carousel','Dialogs and sheets','Feedback and status','Loading','Animations','Media','Typography and layout','Chat','HTML compatibility','Downloads and sources','Search components','No matching components','Component categories','All components','Replay','Pause','Resume'],
 uz:['Tugmalar','Chiplar','Formalar va maydonlar','Sana, vaqt va rang','Slayderlar va jarayon','Navigatsiya','Menyular','Kartalar va karusel','Dialoglar va panellar','Xabarlar va holat','Yuklanish','Animatsiyalar','Media','Tipografiya va joylashuv','Chat','HTML mosligi','Yuklamalar va manbalar','Komponentlarni qidirish','Mos komponent topilmadi','Komponent kataloglari','Barcha komponentlar','Qayta ijro','Pauza','Davom etish'],
 ru:['Кнопки','Чипы','Формы и поля','Дата, время и цвет','Ползунки и прогресс','Навигация','Меню','Карточки и карусель','Диалоги и панели','Уведомления и статус','Загрузка','Анимации','Медиа','Типографика и макет','Чат','Совместимость HTML','Загрузки и исходники','Поиск компонентов','Ничего не найдено','Каталоги компонентов','Все компоненты','Повторить','Пауза','Продолжить'],
 zh:['按钮','标签','表单与输入','日期、时间和颜色','滑块与进度','导航','菜单','卡片与轮播','对话框与面板','反馈与状态','加载','动画','媒体','排版与布局','聊天','HTML 兼容性','下载与源码','搜索组件','没有匹配组件','组件分类','全部组件','重播','暂停','继续'],
 es:['Botones','Chips','Formularios y entradas','Fecha, hora y color','Deslizadores y progreso','Navegación','Menús','Tarjetas y carrusel','Diálogos y paneles','Avisos y estado','Carga','Animaciones','Media','Tipografía y diseño','Chat','Compatibilidad HTML','Descargas y fuentes','Buscar componentes','No hay coincidencias','Categorías de componentes','Todos los componentes','Repetir','Pausa','Continuar'],
 hi:['बटन','चिप्स','फ़ॉर्म और इनपुट','तिथि, समय और रंग','स्लाइडर और प्रगति','नेविगेशन','मेनू','कार्ड और कैरसेल','डायलॉग और शीट','स्थिति और सूचना','लोडिंग','एनिमेशन','मीडिया','टाइपोग्राफी और लेआउट','चैट','HTML संगतता','डाउनलोड और स्रोत','घटक खोजें','कोई मिलान नहीं','घटक श्रेणियाँ','सभी घटक','दोहराएँ','रोकें','जारी रखें'],
 ar:['الأزرار','الشرائح','النماذج والحقول','التاريخ والوقت واللون','أشرطة التمرير والتقدم','التنقل','القوائم','البطاقات والعرض الدوار','الحوارات واللوحات','الإشعارات والحالة','التحميل','الحركات','الوسائط','الطباعة والتخطيط','المحادثة','توافق HTML','التنزيلات والمصادر','البحث عن المكونات','لا توجد نتائج','فئات المكونات','كل المكونات','إعادة التشغيل','إيقاف مؤقت','متابعة'],
 fr:['Boutons','Puces','Formulaires et champs','Date, heure et couleur','Curseurs et progression','Navigation','Menus','Cartes et carrousel','Dialogues et panneaux','Messages et état','Chargement','Animations','Médias','Typographie et mise en page','Chat','Compatibilité HTML','Téléchargements et sources','Rechercher des composants','Aucun résultat','Catégories de composants','Tous les composants','Rejouer','Pause','Reprendre'],
 pt:['Botões','Chips','Formulários e campos','Data, hora e cor','Sliders e progresso','Navegação','Menus','Cartões e carrossel','Diálogos e painéis','Avisos e estado','Carregamento','Animações','Mídia','Tipografia e layout','Chat','Compatibilidade HTML','Downloads e fontes','Pesquisar componentes','Sem resultados','Categorias de componentes','Todos os componentes','Repetir','Pausa','Continuar'],
 de:['Schaltflächen','Chips','Formulare und Eingaben','Datum, Zeit und Farbe','Regler und Fortschritt','Navigation','Menüs','Karten und Karussell','Dialoge und Panels','Meldungen und Status','Laden','Animationen','Medien','Typografie und Layout','Chat','HTML-Kompatibilität','Downloads und Quellen','Komponenten suchen','Keine Treffer','Komponentenkategorien','Alle Komponenten','Wiederholen','Pause','Fortsetzen']
};
export function catalogLocale(id='en'){
 const a=labels[id]||labels.en;
 return {categories:Object.fromEntries(catalogCategories.map((c,i)=>[c.slug,a[i]])),search:a[17],empty:a[18],title:a[19],all:a[20],replay:a[21],pause:a[22],resume:a[23]};
}
export const catalogRoutes=catalogCategories.map(c=>'uilibs/'+c.slug);
export const catalogKeywords={
 tree:"tree project files folder daraxt papka fayl",workflow:"workflow step sequence progress ish jarayoni build test review",
 buttonVariants:'button tugma knopka filled outline ghost primary secondary danger',
 buttonGroup:'button group tugmalar guruhi',iconButtons:'icon ikonka button',fabs:'floating action button fab',
 fabMenu:'floating action button menu fab',segmentedButtons:'segmented segment toggle',splitButtons:'split button dropdown',
 chips:'chip tag filter badge removable',select:'select option dropdown tanlash tanlov',checks:'checkbox chekbox radio switch toggle belgilash',
 forms:'form input fieldset number raqam file fayl text tel url datalist',advancedForms:'password parol textarea izoh email validation search clear',
 fileStatus:'dropzone upload fayl avatar timeline',searchBox:'search qidiruv qidirish filter',
 datetime:'date time month week calendar clock sana soat vaqt oy hafta',color:'color colour rang palitra',
 sliders:'slider range progress meter oraliq jarayon',navigationBar:'navigation bar bottom nav',navigationRail:'navigation rail sidebar yon panel',
 navigationDrawer:'drawer sidebar yon panel',appBars:'app bar header',toolbars:'toolbar',navigation:'tabs breadcrumb pagination accordion',
 menus:'menu dropdown menyu',cards:'card karta kartochka',carousel:'carousel karusel slide',dialogs:'dialog modal oyna',bottomSheet:'bottom sheet panel',sideSheet:'side sheet panel',
 badgeVariants:'badge status nishon',snackbar:'snackbar toast notification undo bildirishnoma',tooltips:'tooltip hint izoh',clock:'clock soat vaqt',
 loadingStyles:'loading spinner progress skeleton dots bars yuklanish',animations:'animation motion fade slide scale pulse spin bounce animatsiya',
 frames:'iframe canvas picture figure svg',media:'audio video player ovoz',typography:'text heading keyboard klaviatura matn',table:'table jadval',lists:'list divider list ro‘yxat',scroll:'scrollbar selection scroll',chat:'chat message xabar voice microphone file',
 legacyText:'acronym abbr strike s del tt kbd samp var center big font basefont nobr blink marquee',
 legacyRuby:'ruby rb rtc',legacyPre:'pre code listing xmp plaintext',legacyLayout:'dir ul ol menu spacer multicol layer ilayer nolayer',legacyActions:'nextid command menuitem dialog button keygen isindex',legacyEmbeds:'frame frameset noframes applet object embed noembed param',legacyMedia:'bgsound audio video',legacyGraphics:'svg math canvas'
};
export function animationHtml(id='en'){
 const t=catalogLocale(id);
 return '<div class="ui-animation-demo" data-ui-animation><div class="ui-animation-grid">'+['fade','slide','scale','pulse','spin','bounce','flip','shimmer'].map(name=>'<div class="ui-animation-cell"><div class="ui-animation-stage"><span class="ui-animation-shape" data-motion="'+name+'" aria-hidden="true">∞</span></div><span>'+name+'</span></div>').join('')+'</div><div class="ui-row"><button type="button" class="ui-primary" data-motion-replay>'+t.replay+'</button><button type="button" data-motion-pause aria-pressed="false" data-pause="'+t.pause+'" data-resume="'+t.resume+'">'+t.pause+'</button></div></div>';
}
