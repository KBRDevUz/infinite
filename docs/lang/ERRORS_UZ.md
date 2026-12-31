# INFINITE — xatolar va to'g'ri yechimlar

`inf check` parse/type/scope/move-flow xatosini topadi. **Runtime error** statik
tekshiruvdan o'tishi mumkin; `inf run`, `inf run-ir`, `inf run-opt` paytida rad
etiladi. Barcha quyidagi juftliklar documentation CI testiga kiritilgan.
Output terminalda `error: path:line:column: ...`; format commandga bog'liq.
Native output faylida source line/column bo'ladi, project mapping uchun
`inf source-map`. Bir faylda ataylab xato va to'g'ri dasturlarni qo'shib qo'ymang.
Har blokni alohida `.infy` faylga saqlang.


## Nuqta-vergul

Har statement oxirida ; bo'lsin.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn main(){print(2)}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(2);}
```

## Main imzosi

main parametrlarsiz, unit return bo'lishi kerak.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn main(x:int){}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(1);}
```

## Duplicate name

Bir xil scope ichida nom qayta e'lon qilinmaydi.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn main(){let x=1;let x=2;}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){let x=1;if true{let x=2;print(x);}print(x);}
```

## E'lon qilinmagan nom

O'zgaruvchini ishlatishdan oldin e'lon qiling.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn main(){print(x);}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){let x=42;print(x);}
```

## O'zgarmas binding

Qayta assignment uchun mut kerak.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn main(){let x=1;x=2;}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){let mut x=1;x=2;print(x);}
```

## Tip mosligi

Bool qiymat int emas.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn main(){let x:bool=1;}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){let x:bool=true;print(x);}
```

## Int va float

Oshkora convert.float kerak.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn main(){print(1+2.0);}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(convert.float(1)+2.0);}
```

## Float singleton

floats literal har elementi float.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn main(){print([1]);}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print([1.0]);}
```

## If bool

Shart bool bo'lsin.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn main(){if 1{print(1);}}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){if 1>0{print(1);}}
```

## Return yo'li

Non-unit funksiya barcha yo'llarda qaytishi kerak.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn f(x:bool)->int{if x{return 1;}}fn main(){}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn f(x:bool)->int{if x{return 1;}else{return 0;}}fn main(){print(f(false));}
```

## Return tipi

Signature va return bir xil tur.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn f()->int{return true;}fn main(){}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn f()->int{return 1;}fn main(){print(f());}
```

## Arity

Builtin argument soni aniq.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn main(){print(math.sqrt(1.0,2.0));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(math.sqrt(4.0));}
```

## Generic type argument

Generic chaqiruvda aniq tip kerak.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn id<T>(x:T)->T{return x;}fn main(){print(id(1));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn id<T>(x:T)->T{return x;}fn main(){print(id::<int>(1));}
```

## Generic aralash element

Homogeneous array bitta tip oladi.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn main(){print(array.new::<int>(1,true));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(array.new::<int>(1,2));}
```

## Move keyin read

Move qilingan slotni o'qish mumkin emas.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn main(){let x=1;let y=move x;print(x);}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){let mut x=1;let y=move x;x=2;print(y);print(x);}
```

## Nolga bo'lish

Static check o'tadi; runtime denominator nolga qarshi tekshiradi.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(1/0);}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){let d=2;if d!=0{print(8/d);}}
```

## Int overflow

i64 maksimum +1 xato; bigint kerak.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(9223372036854775807+1);}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(bigint.parse("9223372036854775807")+bigint.from_int(1));}
```

## Ildiz sohasi

Real sqrt manfiy argumentni rad etadi.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(math.sqrt(-1.0));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(math.sqrt(9.0));}
```

## Logarifm asosi

Asos 1 bo'lishi mumkin emas.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(math.log(1.0,1.0));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(math.log(8.0,2.0));}
```

## Faktorial sig'imi

int.factorial(21) i64 sig'imidan oshadi.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(int.factorial(21));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(bigint.factorial(21));}
```

## Noto'g'ri bigint yozuvi

Bigint matni butun o'nlik ko'rinishida.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(bigint.parse("abc"));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(bigint.parse("12345678901234567890"));}
```

## Decimal div sintaksisi

Decimal operator / emas; scale oshkora ko'rsatiladi.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn main(){print(decimal.from_int(1)/decimal.from_int(3));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(decimal.div(decimal.from_int(1),decimal.from_int(3),6));}
```

## Decimal nol

Scale berilgan bo'lsa ham nolga bo'linmaydi.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(decimal.div(decimal.from_int(1),decimal.from_int(0),6));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(decimal.div(decimal.from_int(1),decimal.from_int(3),6));}
```

## Rational maxraj

Denominator nol bo'lishi mumkin emas.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(rational.from_int(1,0));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(rational.from_int(1,3));}
```

## Matrix shape

rows * cols soni values uzunligiga mos.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(matrix.new(2,2,[1.0]));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(matrix.new(2,2,[1.0,2.0,3.0,4.0]));}
```

## Matrix ordering

Matrix ordering operatorlari yo'q; faqat equality va shape-checked arifmetika.

**Xato (static-error):**

<!-- inf:static-error -->
```inf
fn main(){print(matrix.identity(2)<matrix.identity(2));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(matrix.identity(2)==matrix.identity(2));}
```

## Float vector indeksi

Indeks 0..len-1.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(list.get([],0));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(list.get([2.0],0));}
```

## Generic array indeksi

Index len ga teng bo'lsa get xato.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(array.get::<int>(array.new::<int>(1),1));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(array.get::<int>(array.new::<int>(1),0));}
```

## Bo'sh array

first, last, pop bo'sh array'da xato.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(array.first::<int>(array.new::<int>()));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){let a=array.new::<int>();print(array.is_empty::<int>(a));}
```

## Statistika

Mean uchun kamida bitta namuna.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(stats.mean([]));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(stats.mean([1.0,2.0,3.0]));}
```

## Sample variance

Sample variance uchun kamida ikkita qiymat.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(stats.sample_variance([1.0]));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(stats.sample_variance([1.0,2.0]));}
```

## Quantile

q 0..1 oralig'ida.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(stats.quantile([1.0,2.0],1.1));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(stats.quantile([1.0,2.0],0.5));}
```

## Text slice

Unicode scalar bounded half-open slice.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(text.slice("x",0,5));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(text.slice("salom",0,2));}
```

## FFT radix-2

Uzunlik 2 darajasi bo'lishi kerak.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(signal.fft([1.0,2.0,3.0]));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(signal.fft([1.0,2.0,3.0,4.0]));}
```

## ODE formula state

Bitta initial state bilan y1 yo'q.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(ode.solve("y1",[1.0],0.0,1.0,4,"rk4"));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(ode.solve("y0",[1.0],0.0,1.0,4,"rk4"));}
```

## ODE tolerance

Tolerance finite va musbat.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(ode.adaptive("0",[1.0],0.0,1.0,4,[0.0,0.000001]));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(ode.adaptive("0",[1.0],0.0,1.0,4,[0.000001,0.000001]));}
```

## ODE method

Fixed solver method allowlist: euler/midpoint/heun/rk4.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(ode.solve("0",[1.0],0.0,1.0,4,"unknown"));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(ode.solve("0",[1.0],0.0,1.0,4,"rk4"));}
```

## Shooting bracket

Discrete endpoint residual bracket ichida bo'lsin.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(ode.shoot("y1; 0",[0.0,1.0],[0.0,2.0],[0.0,1.0],10,0.00000001));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(ode.shoot("y1; 0",[0.0,1.0],[0.0,2.0],[0.0,4.0],10,0.00000001));}
```

## Heat stencil

D*dt/dx² <= 0.5, musbat va stable.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(ode.heat([0.0,1.0,0.0],1.0,0.6,2));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(ode.heat([0.0,1.0,0.0],1.0,0.1,2));}
```

## Wave Courant

Courant <= 1, endpoint velocity nol.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(ode.wave([0.0,1.0,0.0],[0.0,0.0,0.0],1.01,1.0,2));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(ode.wave([0.0,1.0,0.0],[0.0,0.0,0.0],0.5,1.0,2));}
```

## HTML allowlist

script tag ui.element allowlist ichida emas; matnni escape qiling.

**Xato (runtime-error):**

<!-- inf:runtime-error -->
```inf
fn main(){print(ui.element("script","text",""));}
```

**To'g'ri:**

<!-- inf:ok -->
```inf
fn main(){print(ui.element("p","<script>text</script>","safe"));}
```

## CLI/loyiha xatolari

| Xato | To'g'ri yo'l |
|---|---|
| .infy emas | Source fayl nomi .infy yoki package directory bo'lsin |
| Native output bor | Yangi filename tanlang; overwrite qilinmaydi |
| rustc yo'q | Host rustc o'rnating yoki interpreter/VM dan foydalaning |
| Lockfile eskirgan | Dependency o'zgarishini audit qilib inf lock bilan yangilang |
| UI output papkasi bor | Boshqa directory tanlang |
| SCSS compiler yo'q | Ishonchli Sass o'rnating va --sass yo'lini bering |
| POST token yo'q | Random bearer secret'ni environment orqali bering |
| Public server | Loopback adapter'ni internetga ochmang; production host adapter va isolation zarur |

Barcha 425 function signature va argument xatolari: [REFERENCE.md](REFERENCE.md).

## Build muammolari

- 5 MB dan katta loyiha yoki o‘yin: INFINITE small-app rejimi rad etadi; Rust workflow’dan foydalaning.
- Rust topilmadi: `--engine infinite` yoki `auto` bilan .infapp yarating; native AOT uchun rustc kerak.
- UI topilmasa: avtomatik monochrome viewer yaratiladi. Mayda xatolar uchun [BUILD](BUILD.md).
