use crate::modules::path::to::module::call as renamed_function;
use crate::modules::path::to::module;

use crate::modules::path as banana;
use crate::modules;

use crate::modules::path::{ to as testing, module_path };
use crate::modules::fruit::*;

pub fn exec() {
    modules::function_in_the_mod_file();

    modules::submodule::call_submodule();
    modules::testing::function_in_the_testing_module();

    module::call();
    banana::to::module::call();

    renamed_function();
    module_path();

    testing::path_to();

    apple::apple();
    orange::orange();
    fruit_module();
}
