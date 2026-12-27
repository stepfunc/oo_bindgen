#![allow(dead_code)]
// ^ the generated bindings include accessors that the glue doesn't use

include!(concat!(env!("OUT_DIR"), "/jni.rs"));
