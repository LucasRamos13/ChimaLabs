# 6. Funções embutidas

Primeiro conjunto (DT-40). Testes em `crates/chimalab-runtime/tests/interpretador.rs` e `algebra_linguagem.rs`. Funções aceitam argumentos posicionais; só `range` aceita nomeados.

## 6.1 Constantes
`pi`, `Inf` (`inf`), `NaN` (`nan`), `eps` (2⁻⁵²), `true`, `false`.

## 6.2 Construção e forma
| Função | Resultado |
|---|---|
| `zeros(n)`, `zeros(r, c, …)`, `ones(…)` | n×n ou r×c×… de zeros ou uns; sem argumentos, 1×1 |
| `eye(n)`, `eye(r, c)` | identidade |
| `range(a, b; length=n)` | n pontos igualmente espaçados, extremos exatos |
| `range(a, b; step=s)` | o mesmo que `a:s:b` |
| `size(A)`, `size(A, d)`, `r, c = size(A)` | dimensões (com várias saídas, a última absorve as restantes) |
| `numel`, `ndims`, `length` (maior dimensão; 0 se vazio), `isempty` | |

Tamanhos são inteiros ≥ 0; arrays acima de 2³¹ elementos dão `chimalab:runtime:arrayGrandeDemais`.

## 6.3 Reduções
`sum`, `mean`, `any`, `all`, `max`, `min` reduzem ao longo da primeira dimensão diferente de 1, ou da dimensão dada (`sum(A, 2)`).
- `sum` usa soma compensada (`sum([1e16 1 -1e16])` é 1); preserva inteiros (com saturação) e `single`.
- `sum([])` é 0; `mean([])` é NaN; `all([])` é verdadeiro; `any([])` é falso.
- `max`/`min` ignoram NaN; `m, i = max(v)` dá o índice (base 1) da primeira ocorrência; `max(a, b)` é elemento a elemento, com expansão implícita.
- `prod` (`prod([])` é 1), `cumsum` (soma compensada corrente) e `cumprod` seguem a mesma regra de dimensão; inteiros saturam a cada passo.
- Resultados complexos com parte imaginária nula voltam a ser reais (`prod([1i 1i])` é −1).

## 6.3.0 Estatística descritiva
| Função | Resultado |
|---|---|
| `median(x)`, `median(x, d)` | mediana ao longo da dimensão (a mesma regra de `sum`); NaN propaga |
| `mode(x)`, `mode(x, d)` | valor mais frequente; empate, o menor; NaN é ignorado |
| `var(x)`, `std(x)`, `var(x, d)`, `std(x, d)` | variância e desvio padrão amostrais (n − 1); `population=true` divide por n |
| `quantile(x, p)`, `quantile(x, p; type=k)` | quantis de todos os elementos de x nas probabilidades p (mesma forma de p); tipos 1 a 9 de Hyndman & Fan, padrão 7 (interpolação linear) |

Complexos ainda não são aceitos. Vazio: NaN.

## 6.3.1 Ordenação, busca e forma
| Função | Resultado |
|---|---|
| `sort(v)`, `s, i = sort(v)` | ordem crescente, estável, NaN no fim; `v[i]` é `s` |
| `sort(v, d)`, `sort(v, "descend")`, `sort(v, d, "descend")` | ao longo da dimensão d; decrescente (NaN continua no fim) |
| `sortrows(A)`, `B, i = sortrows(A, cols)`, `sortrows(A, "descend")` | linhas em ordem lexicográfica, estável; `cols` lista as colunas a comparar, na ordem (negativa: decrescente); `"descend"` inverte todas; NaN no fim; `A[i, :]` é `B` |
| `issorted(v)`, `issorted(v, "descend")`, `issorted(A, "rows")` | verdadeiro se já está na ordem que `sort` (ou `sortrows`) daria |
| `find(x)`, `find(x, k)` | índices lineares (base 1) dos não nulos (NaN conta), os k primeiros; linha para vetor linha, coluna para o resto |
| `reshape(x, r, c, …)`, `reshape(x, [r c])` | mesma ordem de coluna, outra forma; uma dimensão pode ser `-1` (inferida, como no Python) |
| `diag(v)`, `diag(v, k)` | matriz com o vetor na k-ésima diagonal (k > 0 acima) |
| `diag(A)`, `diag(A, k)` | coluna com a k-ésima diagonal de A |
| `diff(x)`, `diff(x, k)`, `diff(x, k, d)` | diferenças sucessivas de ordem k ao longo da primeira dimensão diferente de 1 (ou de d) |
| `flip(x)`, `flip(x, d)` | inverte a ordem ao longo da primeira dimensão diferente de 1 (ou de d) |

Todas mantêm a classe do valor (inteiros, lógicos e caracteres continuam como eram). Complexos se ordenam pelo módulo e, no empate, pelo argumento em (−π, π]: `sort([2, -1, 1i])` dá `[1i, -1, 2]`. Nessa ordem, uma parte imaginária −0 conta como +0. NaN (em qualquer parte) fica no fim.

## 6.3.2 Conjuntos
| Função | Resultado |
|---|---|
| `unique(v)`, `u, i, j = unique(v)` | valores distintos em ordem crescente; cada NaN é distinto e fica no fim; `i` é a primeira ocorrência de cada um e `u[j]` reconstrói `v` |
| `ismember(a, s)`, `tf, loc = ismember(a, s)` | lógico da forma de `a`; `loc` é a primeira posição em `s` (0 se não está); NaN nunca é membro |
| `union(a, b)`, `intersect(a, b)`, `setdiff(a, b)` | ordenados e sem repetição; NaN de `a` fica na união e na diferença, nunca na interseção |

Comparação exata entre classes e com complexos, nas duas partes; um complexo com parte imaginária nula é igual ao real (`ismember(int8(3), [1 2 3])` é verdadeiro; um `int64` sem representação exata em `double` não é igual a nenhum `double`). Linha para vetor linha; coluna para o resto (nas operações binárias, coluna só se as duas entradas forem colunas).

Opções, em textos depois dos dados, em qualquer ordem:
- `"stable"`: em `unique`, `union`, `intersect` e `setdiff`, o resultado segue a ordem da primeira ocorrência (em `a`, ou em `[a b]` na união) em vez da ordem crescente. `"sorted"` é o padrão e pode ser escrito.
- `"rows"`: cada linha de uma matriz 2-D é um elemento. As linhas saem em ordem lexicográfica, numa matriz com as mesmas colunas, e `i`, `j` e os resultados de `ismember` são colunas. Uma linha com NaN nunca é igual a outra. `[]` vale como nenhuma linha. Os dois operandos precisam ter o mesmo número de colunas.
- Exemplos: `unique([3 1 3 2], "stable")` dá `[3 1 2]`; `unique([1 2; 1 2; 0 9], "rows")` dá `[0 9; 1 2]`; `tf, loc = ismember(A, B, "rows")` diz quais linhas de A estão em B e onde.

## 6.3.3 Bits
| Função | Resultado |
|---|---|
| `bitand(a, b)`, `bitor(a, b)`, `bitxor(a, b)` | e, ou e ou exclusivo bit a bit |
| `bitcmp(a)` | complemento (todos os bits da largura invertidos) |
| `bitshift(a, k)` | desloca k bits: à esquerda se k > 0, à direita se k < 0 |
| `bitget(a, p)` | o bit da posição p (1 é o menos significativo), 0 ou 1 |
| `bitset(a, p)`, `bitset(a, p, b)` | a com o bit p ligado (ou igual a b, 0 ou 1) |

- Cada valor é visto como o padrão de bits da sua classe. Inteiros usam a largura da classe (8 a 64 bits); os com sinal usam complemento de dois, então `bitcmp(int8(5))` é −6 e `bitget(int8(-1), 8)` é 1. `double`, lógico e caractere valem como inteiros não negativos de 53 bits (até 2⁵³ − 1, todos exatos), e o resultado é `double`.
- Uma classe inteira se impõe ao `double` do outro operando, que precisa caber nela; duas classes inteiras diferentes são erro (`classesIncompativeis`). Valores negativos, fracionários, NaN ou Inf em `double`, e complexos ou `single`, também são erro.
- À esquerda, os bits que saem da largura se perdem: `bitshift(int8(64), 1)` é −128, e não satura como `int8(64) * 2`. À direita, o deslocamento repete o bit de sinal, isto é, divide por 2ᵏ arredondando para baixo: `bitshift(int8(-7), -1)` é −4.
- Todas trabalham elemento a elemento com expansão de dimensões unitárias.

## 6.4 Elementares (elemento a elemento)
`abs sqrt exp log log10 log2 sin cos tan asin acos atan sinh cosh tanh floor ceil round fix sign mod rem atan2 hypot`.
- `sqrt`, `log`, `log10` e `log2` de negativos, e `asin`/`acos` fora de [−1, 1], dão complexos no ramo principal; funções de complexos usam o ramo principal.
- `fix` trunca em direção a zero; `rem(a, b)` tem o sinal de a (`rem(a, 0)` é NaN), ao contrário de `mod`; `hypot` não estoura (`hypot(1e300, 1e300)`).
- `isnan`, `isinf`, `isfinite` (elemento a elemento, lógicos; num complexo, qualquer parte) e `isreal` (escalar).
- `real`, `imag`, `conj`, `angle` (argumento, em radianos); `class(x)` dá o nome da classe (`"function"` para funções).
- `round` arredonda o meio para longe de zero; `round(x, n)` arredonda em n casas decimais (n negativo: à esquerda da vírgula); `sign(z)` é z/|z|.
- `mod(a, b)` tem o sinal de b; `mod(a, 0)` é a.
- Inteiros aceitam só `abs sign floor ceil round` (as demais pedem `double(…)`).

## 6.4.1 Funções especiais e de inteiros
| Função | Resultado |
|---|---|
| `gamma(x)`, `gammaln(x)`, `psi(x)`, `factorial(n)` | Γ (também complexa), ln Γ (também complexa), digama, n! |
| `erf`, `erfc` (também complexas), `erfcx`, `erfinv`, `erfcinv` | função erro, complementar, escalonada e inversas |
| `zeta(s)`, `expint(x)` | zeta de Riemann; integral exponencial E₁ |
| `beta(a, b)`, `betaln(a, b)` | beta e seu logaritmo, com expansão implícita |
| `besselj(ν, x)`, `bessely(ν, x)`, `besseli(ν, x)`, `besselk(ν, x)` | funções de Bessel de primeira e segunda espécie e modificadas, com expansão implícita |
| `gcd(a, b)`, `lcm(a, b)` | máximo divisor comum e mínimo múltiplo comum (inteiros) |
| `primes(n)`, `isprime(x)`, `factor(n)` | primos até n; teste de primalidade elemento a elemento (não inteiros e negativos dão falso); fatores primos de n |
| `nchoosek(n, k)` | coeficiente binomial; aviso `chimalab:special:perdaDePrecisao` acima de 2⁵³ |

Erros de domínio chegam com `chimalab:special:dominio`.

## 6.4.2 Números aleatórios
| Função | Resultado |
|---|---|
| `rand(…)`, `randn(…)` | uniformes em (0, 1) e normais padrão, com as formas de `zeros` (`rand()`, `rand(n)`, `rand(r, c, …)`) |
| `randi(hi, …)`, `randi([lo, hi], …)` | inteiros uniformes em [1, hi] ou [lo, hi], sem viés |
| `randperm(n)`, `randperm(n, k)` | permutação de 1..n; k elementos distintos |
| `seed(n)`, `seed(n; algorithm="twister")` | recomeça a sequência com a semente n (e, se dado, o algoritmo: `philox`, padrão, `threefry`, `twister`, `mrg32k3a`, `xoshiro256pp`) |

Cada sessão começa com o gerador padrão e semente 0, então repete os mesmos números: resultados reprodutíveis sem configurar nada.

## 6.4.3 Textos
Um texto é um vetor linha de caracteres, com um caractere Unicode por elemento. `"ab" + "cd"` é `"abcd"` (também com `+=`); texto com número ou lógico é erro `chimalab:runtime:classesIncompativeis` (para pôr um número num texto, use `f"…{x}…"`; para a conta com os códigos, `double("a") + 1`); matrizes de caracteres não se concatenam com `+` (`chimalab:runtime:dimensoesIncompativeis`; use `[a b]`).

| Função | Resultado |
|---|---|
| `upper(s)`, `lower(s)` | maiúsculas e minúsculas pelas regras do Unicode (`upper("ß")` é `"SS"`) |
| `strip(s)` | sem os espaços em branco (inclusive tabulações e quebras de linha) das duas pontas |
| `replace(s, de, para)` | troca todas as ocorrências de `de`, da esquerda para a direita e sem sobreposição; `de` vazio é erro |
| `startswith(s, p)`, `endswith(s, p)`, `contains(s, p)` | lógico: `s` começa, termina ou contém `p` (o texto vazio está em todo texto) |
| `str2double(s)` | número escrito em `s` (decimal com sinal e expoente, `Inf`, `NaN`, com espaços nas pontas); texto que não é um número dá NaN |

| `split(s)`, `split(s, sep)` | lista dos pedaços: sem `sep`, separa nos blocos de espaço em branco e ignora as pontas; com `sep`, separa em cada ocorrência e mantém os pedaços vazios (`split("a,,b", ",")` tem 3); `sep` vazio é erro |
| `format(x, formato)`, `format(x)` | texto de `x` como numa f-string: `format(x, ".2f")` é `f"{x:.2f}"` (formato em §5.4) |
| `str(x)` | texto de `x` como numa f-string sem formato: `str(42)` é `"42"`, `"v" + str(3)` é `"v3"` |
| `join(lista, sep)`, `join(lista)` | os textos da lista unidos por `sep` (vazio se omitido); `join(split(s, sep), sep)` é `s` |

Os argumentos são textos de uma linha (`chimalab:execucao:argumentos` para outra classe, `chimalab:runtime:dimensoesIncompativeis` para matriz de caracteres). `upper`, `lower`, `strip`, `replace`, `startswith`, `endswith`, `contains`, `str2double`, `format` e `str` também aceitam uma lista de textos no primeiro argumento e se aplicam a cada elemento: os textos voltam numa lista da mesma forma, os lógicos e números num array da mesma forma (`c[startswith(c, "a")]` filtra). Um erro num elemento diz qual (`elemento 2: …`).

## 6.4.4 Listas e registros
Ver §4.9. `numel`, `size`, `length`, `ndims` e `isempty` valem para listas (pela forma) e registros (1×1); `class` dá `"list"` e `"record"`.

| Função | Resultado |
|---|---|
| `record(nome=valor, …)` | registro com os campos dados, na ordem escrita (o mesmo que `{nome = valor, …}`) |
| `fields(r)` | lista com os nomes dos campos, na ordem de criação |
| `isfield(r, "c")`, `isfield(r, {"a", "b"})` | lógico: o campo existe (falso se `r` não for registro); com uma lista, um lógico por nome |
| `rmfield(r, "c")`, `rmfield(r, {"a", "b"})` | cópia de `r` sem os campos; campo ausente é erro `chimalab:execucao:campoAusente` |
| `islist(x)`, `isrecord(x)` | lógico: `x` é lista; `x` é registro |
| `isequal(a, b, …)` | também com listas (mesma forma, elementos iguais), registros (mesmos campos em qualquer ordem, valores iguais) e dicionários (mesmas chaves em qualquer ordem, valores iguais) |

## 6.4.5 Dicionários
Ver §4.10. `numel`, `length`, `size` (n×1, uma linha por entrada) e `isempty` contam as entradas; `class` dá `"dict"`.

| Função | Resultado |
|---|---|
| `dict()`, `dict(nome=valor, …)`, `dict(chaves, valores)` | dicionário vazio; com chaves de texto; com as chaves e os valores de duas listas (ou arrays) do mesmo tamanho; chave repetida fica com o último valor |
| `keys(d)`, `values(d)` | lista das chaves e lista dos valores, na ordem de inserção |
| `get(d, k, padrao)`, `get(d, k)` | `d[k]`, ou `padrao` (`[]` se omitido) quando a chave não existe |
| `haskey(d, k)` | lógico: a chave existe |
| `rmkey(d, k)`, `rmkey(d, {k1, k2})` | cópia de `d` sem as chaves; chave ausente é erro `chimalab:execucao:chaveAusente` |
| `isdict(x)` | lógico: `x` é dicionário |

## 6.5 Classes
`double single logical char int8 int16 int32 int64 uint8 uint16 uint32 uint64` convertem com as regras da §4.2 (arredondamento do meio para longe de zero, saturação).

## 6.6 Álgebra linear
| Função | Resultado |
|---|---|
| `det(A)`, `inv(A)`, `trace(A)` | determinante, inversa (aviso se singular), traço |
| `norm(x)`, `norm(x, p)` | p = 1, 2, Inf, `"fro"` ou p > 0 (vetores) |
| `rank(A)`, `rank(A, tol)`, `cond(A)` | posto numérico, condicionamento na norma 2 |
| `eig(A)`, `V, D = eig(A)` | autovalores em coluna; A·V = V·D |
| `svd(A)`, `U, S, V = svd(A)` | valores singulares decrescentes; A = U·S·Vᴴ |
| `chol(A)` | R triangular superior com A = Rᴴ·R |
| `L, U, P = lu(A)`, `L, U = lu(A)` | P·A = L·U; com duas saídas, L já permutado (A = L·U) |
| `Q, R = qr(A)`, `qr(A)` | A = Q·R; com uma saída, R |
| `dot(a, b)`, `cross(a, b)` | produto interno (conjuga o primeiro: Σ conj(aᵢ)·bᵢ) e produto vetorial (vetores de 3 elementos) |
| `kron(A, B)` | produto de Kronecker |
| `expm(A)`, `pinv(A)`, `null(A)`, `orth(A)` | exponencial, pseudoinversa, bases do núcleo e da imagem |

Valem para matrizes reais e complexas; resultados complexos com parte imaginária nula voltam a ser reais. Erros da biblioteca chegam com os identificadores `chimalab:linalg:…` (matriz não quadrada, não definida positiva, valores não finitos).

## 6.6.1 Polinômios, sinais e interpolação
| Função | Resultado |
|---|---|
| `polyval(p, x)` | valor do polinômio (coeficientes em potências **decrescentes**, `p[1]·xⁿ + … + p[end]`) em cada elemento de x, inclusive complexo |
| `roots(p)` | raízes em coluna (zeros à esquerda ignorados); reais quando a parte imaginária some |
| `polyfit(x, y, n)`, `p, nr = polyfit(…)` | ajuste de grau n por mínimos quadrados, em linha; `nr` é a norma do resíduo; aviso se o problema for mal condicionado |
| `polyder(p)`, `polyint(p)`, `polyint(p, k)` | derivada e integral do polinômio (k: constante de integração, padrão 0) |
| `poly(r)` | polinômio mônico com as raízes do vetor r, em linha; real quando as raízes complexas vêm em pares conjugados |
| `q, s = deconv(b, a)` | divisão de polinômios: `b = conv(a, q) + s`, com `s` do tamanho de `b`; o primeiro coeficiente de `a` não pode ser zero |
| `polyvalm(p, X)` | p avaliado na matriz quadrada X (`p[1]·Xⁿ + … + p[end]·I`), double real |
| `r, p, k = residue(b, a)` | frações parciais de b/a: resíduos r e polos p em colunas (um polo de multiplicidade m aparece m vezes, o j-ésimo resíduo do grupo multiplica 1/(s − p)ʲ), termo direto k em linha (`[]` se grau(b) < grau(a)); polos próximos são agrupados como repetidos |
| `b, a = invres(r, p, k)`, `invres(r, p)` | desfaz `residue`: numerador b e denominador mônico a; polos complexos e seus resíduos precisam vir em pares conjugados |
| `trapz(y)`, `trapz(x, y)`, `cumtrapz(…)` | regra dos trapézios (acumulada) ao longo da primeira dimensão diferente de 1; x são as abscissas, ou um escalar com o espaçamento |
| `conv(u, v)`, `conv(u, v; shape="same")`, `shape="valid"` | convolução de vetores (produto de polinômios); coluna se u for coluna |
| `fft(x)`, `fft(x, n)`, `fft(x, n, d)`, `ifft(…)` | transformada discreta de Fourier e inversa ao longo da primeira dimensão diferente de 1 (ou d), com preenchimento ou corte em n (`[]` para o tamanho natural) |
| `interp1(x, y, xq)` | interpolação 1-D com a forma de xq; `method=` `"linear"` (padrão), `"nearest"`, `"previous"`, `"next"`, `"pchip"`, `"akima"`, `"makima"`, `"spline"`; `extrap=` `"nan"` (padrão), `"extrapolate"`, `"clamp"` ou um número |

Erros da interpolação chegam com os identificadores `chimalab:interp:…` (pontos duplicados, formas incompatíveis); os da linguagem, com `chimalab:execucao:…`.

## 6.7 Funções que recebem funções
| Função | Resultado |
|---|---|
| `map(f, A)` | f aplicada a cada elemento; mesma forma de A; a classe segue a concatenação dos resultados |
| `integral(f, a, b)`, `v, erro = integral(…)` | ∫ₐᵇ f por quadratura adaptativa (limites infinitos, a > b, integrando complexo); opções `abs_tol`, `rel_tol`, `waypoints` |
| `fzero(f, x0)`, `fzero(f, [a, b])`, `x, fx = fzero(…)` | raiz de f a partir de um chute ou de um intervalo com troca de sinal; opção `tol_x` |
| `fminbnd(f, a, b)`, `x, fx = fminbnd(…)` | mínimo de f em [a, b]; opção `tol_x` |
| `fminsearch(f, x0)`, `x, fx = fminsearch(…)` | mínimo de f de várias variáveis (Nelder–Mead), com x na forma de x0; opções `tol_x`, `tol_fun`, `max_iter` |
| `integral2(f, xa, xb, ya, yb)` | ∫∫ f(x, y) no retângulo (limites numéricos, inclusive infinitos); opções `abs_tol`, `rel_tol` |
| `t, y = ode(f, tspan, y0)` | y' = f(t, y) (nome decidido na resposta 53.A): `t` em coluna, `y` com um estado por linha; `tspan = [t0, tf]` dá os passos do integrador, mais instantes dão a saída exatamente neles; opções `method` (`"dopri5"` padrão, `"bs23"`, `"ndf"`, `"bdf"`, `"radau"`, `"rosenbrock"`), `rel_tol`, `abs_tol` (escalar ou um por componente), `max_step` |

`f` pode ser anônima (`x -> x^2 - 2`), `def` ou embutida (`sqrt`) e deve devolver um escalar (`chimalab:execucao:resultadoNaoEscalar`). Um erro dentro de `f` interrompe a rotina e sai com a posição de dentro de `f`. Quando a integral não garante a tolerância, aparece um aviso `chimalab:integral:…`. Na `ode`, `f(t, y)` recebe `y` em coluna e devolve as n derivadas (`chimalab:execucao:derivadaComTamanhoErrado` se não); término parcial (passo mínimo, valor não finito, limite de passos), rigidez suspeita no método explícito e tolerância elevada aparecem como avisos `chimalab:ode:…`.

## 6.8 Outras
| Função | Efeito |
|---|---|
| `disp(x)` | exibe o valor sem o nome (textos sem aspas) |
| `error(msg)`, `error(id, msg)` | levanta um erro |
| `isequal(a, b, …)` | mesma forma e mesmos valores |
| `who()` | nomes das variáveis do workspace (ou da função em execução) |
| `whos()` | tabela com nome, tamanho, classe e bytes ocupados nesta implementação (`char` usa 4 bytes por caractere) |
| `clear()`, `clear("x", "y")` | apaga todas as variáveis, ou as nomeadas (nome inexistente é ignorado) |
| `help(nome)`, `help("nome")`, `help()` | ajuda tirada desta especificação; `help(f)` de uma função `def` mostra a assinatura |
