//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.logic.java.anyType.clazz
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::java::anyType::ConstructorUtil::ConstructorUtil;
use crate::org::allbinary::logic::java::anyType::InterfaceUtil::InterfaceUtil;
use crate::org::allbinary::logic::java::anyType::MethodUtil::MethodUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ClassUtil {
}


impl ClassUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn viewAll(mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut lineBreak: String) -> String {
        if anyType.is_some() {
            return ClassUtil::viewAll_Class_String(std::any::type_name_of_val(&anyType), lineBreak.clone());
        } else {
            return String::from("Object Null");
        }
    }
    

    // Java overloaded method: Rust needs a different name
    pub fn viewAll_Class_String(mut myClass: &'static str, mut lineBreak: String) -> String {
        if !myClass.is_empty() {
            let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            let mut classes: Vec<&'static str> = jcall!(myClass).getClasses();
            jcall!(stringBuffer).append(lineBreak.clone());
            jcall!(stringBuffer).append(String::from("Class: "));
            jcall!(stringBuffer).append({ let java_type: &str = &myClass; let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } });
            jcall!(stringBuffer).append(String::from(" uses "));
            jcall!(stringBuffer).appendint((classes.len() as i32).clone());
            jcall!(stringBuffer).append(String::from(" other classes"));
            jcall!(stringBuffer).append(lineBreak.clone());
            jcall!(stringBuffer).append(lineBreak.clone());
            jcall!(stringBuffer).append(String::from("Classes: "));
            jcall!(stringBuffer).append(lineBreak.clone());
            for index in (0..(classes.len() as i32)) {
                jcall!(stringBuffer).append(String::from("Class: "));
                jcall!(stringBuffer).append({ let java_type: &str = &classes[(index) as usize]; let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } });
                jcall!(stringBuffer).append(lineBreak.clone());
            }
            jcall!(stringBuffer).append(InterfaceUtil::viewAll(myClass.clone(), lineBreak.clone()));
            jcall!(stringBuffer).append(lineBreak.clone());
            jcall!(stringBuffer).append(ConstructorUtil::viewAll(myClass.clone(), lineBreak.clone()));
            jcall!(stringBuffer).append(lineBreak.clone());
            jcall!(stringBuffer).append(MethodUtil::viewAll(myClass.clone(), lineBreak.clone()));
            return jcall!(stringBuffer).toString();
        } else {
            return String::from("Class Null");
        }
    }
}

