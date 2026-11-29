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
// use crate::java::lang::reflect::Constructor::Constructor;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonSeps::CommonSeps;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ConstructorUtil {
}


impl ConstructorUtil {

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
        let mut constructor: Vec<Option<Rc<RefCell<Constructor>>>> = jcall!(myClass).getConstructors();
        jcall!(stringBuffer).append(String::from("Constructors: "));
        jcall!(stringBuffer).append(lineBreak.clone());
        for index in (0..(constructor.len() as i32)) {
            jcall!(stringBuffer).append(ConstructorUtil::view(constructor[(index) as usize].clone(), lineBreak.clone()));
        }
        return jcall!(stringBuffer).toString();
    }
    

    pub fn view(mut constructor: Option<Rc<RefCell<Constructor>>>, mut lineBreak: String) -> String {
        if constructor.is_some() {
            let mut commonSeps: Option<Rc<RefCell<CommonSeps>>> = CommonSeps::getInstance();
            let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            jcall!(stringBuffer).append(jcall!(constructor).getName());
            let mut classes: Vec<&'static str> = jcall!(constructor).getParameterTypes();
            for index in (0..(classes.len() as i32)) {
                jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).SPACE.clone(); java_field }).clone());
                jcall!(stringBuffer).append({ let java_type: &str = &classes[(index) as usize]; let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } });
                jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).COLON.clone(); java_field }).clone());
                jcall!(stringBuffer).appendint(index.clone());
            }
            jcall!(stringBuffer).append(lineBreak.clone());
            return jcall!(stringBuffer).toString();
        } else {
            return String::from("Constructor Null");
        }
    }
}

