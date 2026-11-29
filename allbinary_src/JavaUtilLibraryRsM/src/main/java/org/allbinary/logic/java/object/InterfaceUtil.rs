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
// package org.allbinary.logic.java.anyType
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonSeps::CommonSeps;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct InterfaceUtil {
}


impl InterfaceUtil {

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
    

    pub fn viewAll(mut myClass: &'static str, mut lineBreak: String) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut interfaces: Vec<&'static str> = jcall!(myClass).getInterfaces();
        jcall!(stringBuffer).append(lineBreak.clone());
        jcall!(stringBuffer).append(String::from("Interfaces: "));
        jcall!(stringBuffer).append(lineBreak.clone());
        for index in (0..(interfaces.len() as i32)) {
            jcall!(stringBuffer).append(String::from("Interface: "));
            jcall!(stringBuffer).append({ let java_type: &str = &interfaces[(index) as usize]; let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } });
            jcall!(stringBuffer).append(lineBreak.clone());
        }
        return jcall!(stringBuffer).toString();
    }
    

    pub fn getClass(mut interfaceName: String, mut interfaces: Vec<&'static str>) -> &'static str {
        if true && !interfaces.is_empty() && (interfaces.len() as i32) > 0 {
            for index in (0..(interfaces.len() as i32)) {
                if jcall!({ let java_type: &str = &interfaces[(index) as usize]; let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } }).indexOf(interfaceName.clone()) >= 0 {
                    return interfaces[(index) as usize].clone();
                }
            }
        }
        return None;
    }
    

    pub fn isImplemented(mut clazz: &'static str, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> bool {
        let mut classes: Vec<&'static str> = jcall!(std::any::type_name_of_val(&anyType)).getInterfaces();
        for index in (0..(classes.len() as i32)) {
            if jcall!({ let java_type: &str = &clazz; let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } }).compareTo({ let java_type: &str = &classes[(index) as usize]; let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } }) == 0 {
                return true;
            }
        }
        return false;
    }
    

    // Java overloaded method: Rust needs a different name
    pub fn isImplemented_String_Any(mut className: String, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> bool {
        let mut classes: Vec<&'static str> = jcall!(std::any::type_name_of_val(&anyType)).getInterfaces();
        for index in (0..(classes.len() as i32)) {
            if jcall!({ let java_type: &str = &classes[(index) as usize]; let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } }).indexOf(className.clone()) == 0 {
                return true;
            }
        }
        return false;
    }
    

    pub fn isImplementedView(mut clazz: &'static str, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut classes: Vec<&'static str> = jcall!(std::any::type_name_of_val(&anyType)).getInterfaces();
        jcall!(stringBuffer).append(String::from("isImplementedView: \n"));
        for index in (0..(classes.len() as i32)) {
            jcall!(stringBuffer).append({ let java_type: &str = &clazz; let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } });
            jcall!(stringBuffer).append(String::from(" should be = "));
            jcall!(stringBuffer).append({ let java_type: &str = &classes[(index) as usize]; let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } });
            jcall!(stringBuffer).append({ let java_type: &str = &classes[(index) as usize]; let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } });
            jcall!(stringBuffer).append(({ let java_field = jcall!(CommonSeps::getInstance()).NEW_LINE.clone(); java_field }).clone());
        }
        return jcall!(stringBuffer).toString();
    }
}

