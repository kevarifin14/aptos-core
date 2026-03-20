# Design: Public Constants

## Problem

Move constants are always module-private: there is no way to export a named constant value to callers in other modules. Module authors who want to share a value must either duplicate it in every consumer or wrap it in a hand-written getter function. Neither approach is recognized by the toolchain as a constant.

## Goal

Allow `const` declarations to carry `public`, `package`, or `friend` visibility, making their values accessible to callers outside the defining module.

## Design

### Visibility on Constants

At language version 2.5 and above, constants may carry an optional visibility qualifier:

```move
public const MAX: u64 = 100;
package const INTERNAL_LIMIT: u64 = 50;
friend const SHARED: bool = true;
// (no qualifier) = private, unchanged behavior
```

- `public` constants are accessible from any module.
- `package` constants are accessible from modules at the same address.
- `friend` constants are accessible from modules listed in the defining module's `friend` declarations.
- Private constants (no qualifier) behave exactly as before.

### Accessor Functions (`const$NAME`)

Visibility is implemented entirely at the bytecode level through compiler-generated accessor functions. For each non-private constant `NAME`, the compiler emits a function named `const$NAME` whose body loads and returns the constant's value. Cross-module callers invoke this accessor at runtime.

The accessor carries file-format attributes that enforce the semantics:

| Constant visibility | Accessor attributes |
|---|---|
| `public` | `ConstantAccessor`, `Persistent` |
| `package` | `ConstantAccessor` |
| `friend` | `ConstantAccessor` |

`ConstantAccessor` (new in bytecode VERSION_11) marks the function as a compiler-generated accessor. `Persistent` prevents the accessor from being removed on upgrade, enforcing that a published `public const` remains accessible.

Same-module access is always inlined as a literal load instruction and never goes through the accessor. The accessor exists solely for cross-module callers.

### Upgrade Compatibility Rules

For `public` constants:

| Change | Allowed? |
|---|---|
| Value changed | ✓ |
| Constant removed | ✗ (accessor is `Persistent`) |

For `package` and `friend` constants:

| Change | Allowed? |
|---|---|
| Value changed | ✓ |
| Constant removed | ✓ |

### Bytecode Verifier Invariants

The bytecode verifier checks that every `ConstantAccessor`-marked function has a structurally valid body: a single load instruction whose type matches the constant's declared type, followed by `Ret`. This ensures the accessor cannot be misused as an arbitrary function and that the value it returns is always a compile-time constant.

## Non-Goals

- **No new VM instruction.** Cross-module access uses the existing `Call` instruction to the `const$NAME` accessor; same-module access uses the existing typed load.
- **No value-stability guarantee.** Freezing a public constant's value against upgrades is a separate feature not included in this PR.
- **No transaction argument changes.** Constants are not transaction arguments.
