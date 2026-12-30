# Explicit generics and homogeneous arrays (experimental)

## Generic functions

```inf
fn identity<T>(x: T) -> T {
    return move x;
}

fn first<T>(values: array<T>) -> T {
    return array.first::<T>(values);
}

fn main() {
    print(identity::<int>(42));
    print(identity::<string>("hello"));
    print(first::<int>(array.new::<int>(1, 2, 3)));
}
```

Declare up to four distinct type parameters in `fn name<T,U>(...)`. Type parameters may be used in parameter/return/local types, generic call arguments and array element types. Call with explicit `name::<int,string>(...)`; no inference, bounds/traits, generic structs, overloads, dynamic dispatch or unit type arguments. A concrete array can itself be substituted for a type parameter, but arrays may not contain arrays. Generic main is invalid.

Before ordinary static checking, the compiler substitutes concrete types and creates one specialization per function/type-argument tuple (deterministic internal names). All ordinary functions and each instantiated specialization are statically type-checked. Uninstantiated template bodies are parsed but their concrete operators, call types and return paths are checked at instantiation; no universal generic-body correctness guarantee. Generic recursion works for valid specializations, including forwarding and mutual calls. The compiler limits input/expanded functions to 512, distinct specializations to 128, and generated statement/expression nodes to 100,000. Original standalone source/token/nesting and project graph limits still apply. Linked local library functions can be instantiated across direct dependency aliases with original source spans; `array` is a reserved dependency alias. Existing comparison syntax and float-vector literals remain unchanged.

## Immutable array values

`array<T>` accepts one concrete non-unit non-array type: int, float, bool, string, floats, bigint, decimal, matrix, rational or complex. Arrays are immutable homogeneous references to storage; ordinary read copies the reference, explicit move invalidates the source binding. Changing an array returns a new array (assign it to a mutable binding if desired); old arrays remain unchanged. No nested generic arrays, map, set or borrowed mutable element references. An array of existing `floats` or `matrix` values is allowed. Equality checks equal type and elements. Other operators on array values are unsupported. Strings inside printed arrays are quoted/escaped; standalone strings still print unquoted.

Array length <= 4096; logical aggregate payload <= 4 MiB including fixed 64-byte accounting per element plus string/numeric/vector/matrix payload estimate. This is a deterministic per-value reliability bound, not actual heap measurement or a complete process memory quota. Output is incrementally formatted within the existing 1 MiB output cap; large formatted arrays error rather than allocate an unbounded display string. Since ordinary reads share values, no ownership uniqueness guarantee is made.

### Generic collection operations

All calls require an explicit element type, e.g. `array.push::<int>(a, 4)`. The compiler verifies concrete parameter/result types and arity, including a dedicated checked IR instruction; runtime verifies bounds and types. The native emitter uses the same primitive collection module. Indices are zero-based; slices use half-open [start,end) ranges.

| Function | Signature | Behavior |
|---|---|---|
| new | (T...) -> array<T> | Construct from zero or more elements |
| len | (array<T>) -> int | Number of elements |
| is_empty | (array<T>) -> bool | Empty test |
| get | (array<T>, int) -> T | Value at valid index |
| set | (array<T>, int, T) -> array<T> | Replace indexed element |
| push | (array<T>, T) -> array<T> | Append element |
| pop | (array<T>) -> array<T> | Remove last; error if empty |
| remove | (array<T>, int) -> array<T> | Remove indexed element |
| insert | (array<T>, int, T) -> array<T> | Insert before index, length permits append |
| concat | (array<T>, array<T>) -> array<T> | Concatenate |
| slice | (array<T>, int, int) -> array<T> | Half-open range, start <= end <= length |
| reverse | (array<T>) -> array<T> | Reverse order |
| contains | (array<T>, T) -> bool | Member equality |
| index_of | (array<T>, T) -> int | First matching index, -1 if missing |
| count | (array<T>, T) -> int | Matching elements |
| repeat | (T, int) -> array<T> | Repeat element count in 0..4096 |
| swap | (array<T>, int, int) -> array<T> | Swap two valid indices |
| first | (array<T>) -> T | First element; error if empty |
| last | (array<T>) -> T | Last element; error if empty |
| clear | (array<T>) -> array<T> | Empty array of same element type |
| dedup | (array<T>) -> array<T> | Remove consecutive equal elements |

`inf builtins` lists the 404 fixed signatures plus 21 parametric collection operations; these are not 210 independently named static builtins. Existing scientific `floats` operations still accept their original specialized vectors.

Array element assignment is supported on a mutable binding; aliases retain value semantics. See [LANGUAGE](LANGUAGE.md) for record/class limitations.
