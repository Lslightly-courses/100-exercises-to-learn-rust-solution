use myproc_macro::{tlborm_attribute, tlborm_fn_macro, TlbormDerive};

fn test_tlborm() {
    tlborm_fn_macro!(be quick; time is mana);
}

#[tlborm_attribute]
fn foo() {}

#[tlborm_attribute(attributes are pretty handsome)]
fn bar() {}

#[derive(TlbormDerive)]
struct Foo {
    #[tlborm_helper]
    field: u32,
}



