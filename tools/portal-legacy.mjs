// Copyright 2026 KBRDevUz and INFINITE contributors — MIT.
// One catalog drives the portal, code samples, coverage tests and compatibility inventory.
const escape=s=>String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;').replace(/'/g,'&#39;');
const locales={
 en:['HTML element reference','Find an HTML tag','Modern native element','Compatibility replacement','Legacy elements are shown through safe modern equivalents, not obsolete browser/plugin behavior.','No automatic playback, flashing or plugins.','No key generation, external plugins or executable content.','Open','Close','Search','Done','No matching elements'],
 uz:['HTML elementlari qo‘llanmasi','HTML tegini qidiring','Zamonaviy nativ element','Moslik uchun muqobil','Eski teglar xavfsiz zamonaviy muqobillar bilan ko‘rsatiladi, eski brauzer yoki plagin xatti-harakati yoqilmaydi.','Avtomatik ijro, miltillash va plaginlar yo‘q.','Kalit yaratilmaydi, tashqi plagin yoki bajariluvchi kontent yo‘q.','Ochish','Yopish','Qidirish','Bajarildi','Mos element topilmadi'],
 ru:['Справочник HTML','Поиск HTML-тега','Современный нативный элемент','Безопасная замена','Устаревшие теги показаны через безопасные современные аналоги, без включения старых функций браузера и плагинов.','Без автозапуска, мигания и плагинов.','Без генерации ключей, внешних плагинов и исполняемого содержимого.','Открыть','Закрыть','Поиск','Готово','Нет подходящих элементов'],
 zh:['HTML 元素参考','查找 HTML 标签','现代原生元素','兼容替代','旧标签用安全的现代替代方式展示，不启用过时的浏览器或插件行为。','无自动播放、闪烁或插件。','不生成密钥，不加载外部插件或可执行内容。','打开','关闭','搜索','完成','未找到匹配元素'],
 es:['Referencia de elementos HTML','Buscar etiqueta HTML','Elemento nativo moderno','Sustituto compatible','Las etiquetas obsoletas se muestran mediante alternativas modernas seguras, sin activar funciones antiguas ni complementos.','Sin reproducción automática, parpadeo ni complementos.','Sin generación de claves, complementos externos ni contenido ejecutable.','Abrir','Cerrar','Buscar','Listo','No hay elementos coincidentes'],
 hi:['HTML एलिमेंट संदर्भ','HTML टैग खोजें','आधुनिक नेटिव एलिमेंट','संगत विकल्प','पुराने टैग सुरक्षित आधुनिक विकल्पों से दिखाए जाते हैं; पुराने ब्राउज़र या प्लगइन व्यवहार सक्रिय नहीं होते।','ऑटोप्ले, चमकना या प्लगइन नहीं।','कुंजी निर्माण, बाहरी प्लगइन या निष्पादन सामग्री नहीं।','खोलें','बंद करें','खोजें','हो गया','कोई मेल नहीं'],
 ar:['مرجع عناصر HTML','ابحث عن وسم HTML','عنصر أصلي حديث','بديل للتوافق','تُعرض الوسوم القديمة ببدائل حديثة آمنة دون تفعيل وظائف المتصفح أو الإضافات القديمة.','لا تشغيل تلقائي أو وميض أو إضافات.','لا توليد مفاتيح أو إضافات خارجية أو محتوى تنفيذي.','فتح','إغلاق','بحث','تم','لا توجد عناصر مطابقة'],
 fr:['Référence des éléments HTML','Chercher une balise HTML','Élément natif moderne','Remplacement compatible','Les anciennes balises sont représentées par des équivalents modernes sûrs, sans activer les comportements obsolètes du navigateur ou des plugins.','Sans lecture automatique, clignotement ni plugin.','Sans génération de clés, plugin externe ni contenu exécutable.','Ouvrir','Fermer','Chercher','Terminé','Aucun élément correspondant'],
 pt:['Referência de elementos HTML','Buscar tag HTML','Elemento nativo moderno','Substituto compatível','Tags obsoletas são demonstradas com alternativas modernas seguras, sem ativar comportamentos antigos do navegador ou plugins.','Sem reprodução automática, piscar ou plugins.','Sem gerar chaves, plugins externos ou conteúdo executável.','Abrir','Fechar','Buscar','Concluído','Nenhum elemento correspondente'],
 de:['HTML-Elementreferenz','HTML-Tag suchen','Modernes natives Element','Kompatibler Ersatz','Veraltete Tags werden durch sichere moderne Alternativen gezeigt, ohne alte Browser- oder Plugin-Funktionen zu aktivieren.','Keine automatische Wiedergabe, kein Blinken und keine Plugins.','Keine Schlüsselerzeugung, externen Plugins oder ausführbaren Inhalte.','Öffnen','Schließen','Suchen','Fertig','Keine passenden Elemente']
};
export const legacyText=id=>Object.fromEntries(['title','search','native','replacement','notice','motion','security','open','close','find','done','empty'].map((k,i)=>[k,(locales[id]||locales.en)[i]]));
const tags=(list)=>list.trim().split(/\s+/);
const row=(obsolete,modern,html)=>({obsolete:tags(obsolete).filter(Boolean),modern:tags(modern).filter(Boolean),html});
const svg='<svg class="ui-vector-demo" viewBox="0 0 240 100" role="img" aria-label="INFINITE vector graphic"><rect x="2" y="2" width="236" height="96" rx="12" fill="var(--ui-raised)" stroke="var(--ui-line)"/><path d="M120 50 C88 12 42 12 42 50 S88 88 120 50 S198 12 198 50 S152 88 120 50" fill="none" stroke="currentColor" stroke-width="7" stroke-linecap="round"/><circle cx="120" cy="50" r="3" fill="currentColor"/></svg>';
const vectorData='data:image/svg+xml,'+encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 70"><rect width="120" height="70" rx="8" fill="#80847a"/><path d="M60 35C45 15 15 15 15 35S45 55 60 35S105 15 105 35S75 55 60 35" fill="none" stroke="white" stroke-width="4"/></svg>');
export const compatibilityGroups={
 legacyText:{title:'Text · HTML 1–4',rows:[
  row('acronym','abbr','<abbr title="Application Programming Interface">API</abbr> · <abbr title="HyperText Markup Language">HTML</abbr>'),
  row('strike','s del','<s>Old value</s> · <del>42</del> <ins>84</ins>'),
  row('tt','code kbd samp var','<code>fn main()</code> <kbd>Ctrl</kbd> <kbd>Enter</kbd> <samp>stdout</samp> <var>x</var>'),
  row('nobr','span','<div class="ui-nowrap-demo"><span class="legacy-nobr">INFINITE — no line break</span></div>'),
  row('center big font basefont','div span','<div class="legacy-center"><span class="legacy-big">INFINITE</span> <span class="legacy-font">Typeface</span></div>')
 ]},
 legacyRuby:{title:'Ruby annotations',rows:[
  row('rb rtc','ruby rt rp','<div class="ui-ruby-demo"><ruby>無限<rp>(</rp><rt>むげん</rt><rp>)</rp></ruby> · <ruby>漢<rt>かん</rt>字<rt>じ</rt></ruby></div>'),
  row('','ruby','<ruby>∞<rt>infinity</rt></ruby>')
 ]},
 legacyPre:{title:'Preformatted text',rows:[
  row('listing xmp plaintext','pre code','<pre class="legacy-listing legacy-plaintext"><code>&lt;listing&gt;fn main()&lt;/listing&gt;\n&lt;xmp&gt;&lt;p&gt;INFINITE&lt;/p&gt;&lt;/xmp&gt;\n&lt;plaintext&gt;Raw text — safely escaped</code></pre>')
 ]},
 legacyLayout:{title:'Historical layout',rows:[
  row('spacer multicol','div section','<div class="ui-legacy-columns"><div>Column A</div><div>Column B</div></div><div class="ui-legacy-spacer" aria-hidden="true"></div><div class="ui-muted">CSS gap</div>'),
  row('dir','ul ol menu','<div class="ui-legacy-columns"><ul><li>alpha</li><li>beta</li></ul><ol><li>build</li><li>test</li></ol><menu><li>run</li><li>check</li></menu></div>'),
  row('layer ilayer nolayer','div section','<div class="ui-legacy-layers"><div>Layer 01</div><div>Layer 02</div><div>Layer 03</div></div>')
 ]},
 legacyActions:{title:'Commands · interaction',rows:[
  row('nextid','button','<div data-ui-legacy-action class="ui-row"><button type="button" data-legacy-action="ID 01">ID 01</button><output aria-live="polite" data-legacy-output>ID 00</output></div>'),
  row('menuitem command','menu button','<div class="ui-stack" data-ui-legacy-action><menu class="ui-legacy-menu"><li><button type="button" data-legacy-action="New">New</button></li><li><button type="button" data-legacy-action="Open">Open</button></li><li><button type="button" data-legacy-action="Save">Save</button></li></menu><output aria-live="polite" data-legacy-output>—</output></div>'),
  row('isindex','input','<div data-ui-legacy-search class="ui-stack"><label class="ui-field"><span>Search</span><input type="search" aria-label="Search local items" placeholder="INFINITE"></label><ul><li>INFINITE</li><li>HTML</li><li>CSS</li></ul></div>'),
  row('keygen','button','<button type="button" class="ui-secondary" disabled>keygen</button><p class="ui-muted" data-legacy-security></p>'),
  row('','button dialog','<div data-ui-dialog class="ui-stack"><button type="button" class="ui-primary" data-dialog-open data-legacy-open>Open</button><dialog aria-label="Dialog"><h3>INFINITE</h3><form method="dialog"><button class="ui-primary" data-legacy-close>Close</button></form></dialog></div>')
 ]},
 legacyEmbeds:{title:'Frames · embeds',rows:[
  row('frame frameset noframes','iframe div','<div class="ui-legacy-columns"><div class="ui-legacy-embed"><iframe title="Local left frame" sandbox srcdoc="&lt;p&gt;INFINITE · A&lt;/p&gt;"></iframe></div><div class="ui-legacy-embed"><iframe title="Local right frame" sandbox srcdoc="&lt;p&gt;INFINITE · B&lt;/p&gt;"></iframe></div></div>'),
  row('applet param noembed','object embed','<div class="ui-legacy-columns"><object class="ui-legacy-object" type="image/svg+xml" data="'+vectorData+'" aria-label="Local SVG object">INFINITE vector</object><embed class="ui-legacy-object" type="image/svg+xml" src="'+vectorData+'" title="Local SVG embed"></div><p class="ui-muted" data-legacy-security></p><pre><code>&lt;param name="preview" value="local"&gt;</code></pre>'),
  row('','canvas','<canvas class="ui-legacy-canvas" data-ui-vector width="240" height="100" aria-label="INFINITE canvas"></canvas>')
 ]},
 legacyMedia:{title:'Media · motion',rows:[
  row('bgsound','audio video','<div class="ui-stack"><div class="ui-media-player" data-ui-media><audio controls preload="none" src="__AUDIO__" aria-label="Local audio test"></audio></div><div class="ui-media-player" data-ui-media><video controls preload="metadata" muted playsinline src="__VIDEO__" aria-label="Local silent video"></video></div><p class="ui-muted" data-legacy-motion></p></div>'),
  row('blink marquee','span','<div class="ui-legacy-motion"><span class="legacy-marquee">MARQUEE</span><span class="legacy-blink">BLINK</span></div><p class="ui-muted" data-legacy-motion></p>')
 ]},
 legacyGraphics:{title:'SVG · MathML',rows:[
  row('','svg',svg),
  row('','math','<div class="ui-math-demo"><math display="block" aria-label="Quadratic formula"><mrow><mi>x</mi><mo>=</mo><mfrac><mrow><mo>−</mo><mi>b</mi><mo>±</mo><msqrt><mrow><msup><mi>b</mi><mn>2</mn></msup><mo>−</mo><mn>4</mn><mi>a</mi><mi>c</mi></mrow></msqrt></mrow><mrow><mn>2</mn><mi>a</mi></mrow></mfrac></mrow></math></div>')
 ]}
};
export function compatibilityHtml(key,{id='en',audio='test-tone.wav',video='preview.webm'}={}){
 const t=legacyText(id);
 return '<div class="ui-legacy-group">'+compatibilityGroups[key].rows.map(r=>{
  const tagList=[...r.obsolete,...r.modern];
  const display=r.html.replaceAll('__AUDIO__',escape(audio)).replaceAll('__VIDEO__',escape(video))
   .replaceAll('data-legacy-security></p>','data-legacy-security>'+escape(t.security)+'</p>')
   .replaceAll('data-legacy-motion></p>','data-legacy-motion>'+escape(t.motion)+'</p>')
   .replace('data-legacy-open>Open','data-legacy-open>'+escape(t.open)).replace('data-legacy-close>Close','data-legacy-close>'+escape(t.close))
   .replace('<span>Search</span>','<span>'+escape(t.find)+'</span>');
  const codes=a=>a.map(tag=>'<code>'+escape('<'+tag+'>')+'</code>').join(' ');
  return '<div class="ui-legacy-row" data-legacy-tags="'+escape(tagList.join(' '))+'"><div class="ui-legacy-label"><small>'+escape(r.obsolete.length?t.replacement:t.native)+'</small><div>'+codes(r.obsolete)+(r.obsolete.length?' <span aria-hidden="true">→</span> ':'')+codes(r.modern)+'</div></div><div class="ui-legacy-preview">'+display+'</div></div>';
 }).join('')+'</div>';
}
const groupTitles={
 en:['Text · HTML 1–4','Ruby annotations','Preformatted text','Historical layout','Commands · interaction','Frames · embeds','Media · motion','SVG · MathML'],
 uz:['Matn · HTML 1–4','Ruby izohlari','Formatlangan matn','Tarixiy joylashuv','Buyruqlar · amallar','Freym va joylash','Media va harakat','SVG · MathML'],
 ru:['Текст · HTML 1–4','Аннотации Ruby','Форматированный текст','Историческая разметка','Команды и действия','Фреймы и встраивание','Медиа и движение','SVG · MathML'],
 zh:['文本 · HTML 1–4','Ruby 注释','预格式化文本','历史布局','命令与交互','框架与嵌入','媒体与动态','SVG · MathML'],
 es:['Texto · HTML 1–4','Anotaciones ruby','Texto preformateado','Diseño histórico','Comandos e interacción','Marcos e incrustaciones','Multimedia y movimiento','SVG · MathML'],
 hi:['पाठ · HTML 1–4','रूबी टिप्पणियाँ','पूर्व स्वरूपित पाठ','ऐतिहासिक लेआउट','कमांड और क्रियाएँ','फ़्रेम और एम्बेड','मीडिया और गति','SVG · MathML'],
 ar:['النص · HTML 1–4','تعليقات روبي','نص منسق مسبقًا','تخطيط تاريخي','الأوامر والتفاعل','الإطارات والتضمين','الوسائط والحركة','SVG · MathML'],
 fr:['Texte · HTML 1–4','Annotations ruby','Texte préformaté','Mise en page historique','Commandes et interactions','Cadres et intégration','Médias et mouvement','SVG · MathML'],
 pt:['Texto · HTML 1–4','Anotações ruby','Texto pré-formatado','Layout histórico','Comandos e interação','Quadros e incorporação','Mídia e movimento','SVG · MathML'],
 de:['Text · HTML 1–4','Ruby-Anmerkungen','Vorformatierter Text','Historisches Layout','Befehle und Interaktion','Frames und Einbettung','Medien und Bewegung','SVG · MathML']
};
export const legacyGroupTitle=(key,id)=> (groupTitles[id]||groupTitles.en)[Object.keys(compatibilityGroups).indexOf(key)]||key;
export const compatibilityInventory=Object.entries(compatibilityGroups).flatMap(([sample,group])=>group.rows.map(r=>({sample,obsolete:r.obsolete,modern:r.modern,mode:r.obsolete.length?'safe-modern-substitute':'native'})));
export const compatibilitySamples=Object.fromEntries(Object.entries(compatibilityGroups).map(([key,g])=>[key,{title:g.title,html:compatibilityHtml(key),selectors:['.ui-legacy','.ui-vector-demo','.ui-math-demo','.ui-ruby-demo','.ui-nowrap-demo','ruby{','rt{','math{','pre{','code,kbd','acronym,','dialog{','dialog::backdrop','img,picture','button,','.legacy-','nobr{','.ui-media','.ui-control','.ui-range']}]));
