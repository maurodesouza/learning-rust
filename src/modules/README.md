# Modules

```rs
mod name
```

It will looks for name.rs or /name/mod.rs

Or you can load a file directly, outside the standard structure:

```
#[path = "relative/path/to/file.rs"]
mod name;
```

**Once modules are properly declared (with mod), you can use**

```rs
use crate::path::to::module;    // → from the crate root
use super::..;                  // → from the parent module
use self::..;                   // → from the current module
```

You can also directly call functions like:

```rs
crate::module::function();
super::module::function();
self::other_module::function();
```

```rs
use crate::path;                                                // → Import entire module      path::func()
use crate::path::*;                                             // → Import everything public  func()
use crate::path::func;                                          // → Import a specific thing
use crate::path::{ func1, func2, module };                      // → Select what do you want to import

// Renamed things

use crate::path as another_name;
use crate::path::{ func1 as func2, module as another_name };
```
