use super::Code;
use wasmtime::component::Component;

#[test]
fn a_component_loads_as_either() {
    let empty = b"\0asm\x0d\0\x01\0";
    for code in [Code::Native, Code::Interpreted] {
        let engine = code.engine().unwrap();
        assert_eq!(engine.is_pulley(), code == Code::Interpreted);
        Component::new(&engine, empty).unwrap();
    }
}
