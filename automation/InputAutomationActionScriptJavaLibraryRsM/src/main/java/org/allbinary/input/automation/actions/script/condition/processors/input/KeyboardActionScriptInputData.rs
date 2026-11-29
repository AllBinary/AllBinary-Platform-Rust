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
// package org.allbinary.input.automation.actions.script.condition.processors.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct KeyboardActionScriptInputData {
}

pub static mut KeyboardActionScriptInputData_NAME: std::cell::LazyCell<String> = std::cell::LazyCell::new(|| String::from("KEY_ACTION_INPUT_NAME"));
pub static mut KeyboardActionScriptInputData_KEY: std::cell::LazyCell<String> = std::cell::LazyCell::new(|| String::from("KEY_ACTION_INPUT_KEY"));
pub static mut KeyboardActionScriptInputData_DELAY_BETWEEN_KEYS: std::cell::LazyCell<String> = std::cell::LazyCell::new(|| String::from("KEY_ACTION_INPUT_DELAY_BETWEEN_KEYS"));
pub static mut KeyboardActionScriptInputData_PRESS: std::cell::LazyCell<String> = std::cell::LazyCell::new(|| String::from("KEY_ACTION_INPUT_PRESS"));
pub static mut KeyboardActionScriptInputData_RELEASE: std::cell::LazyCell<String> = std::cell::LazyCell::new(|| String::from("KEY_ACTION_INPUT_RELEASE"));

impl KeyboardActionScriptInputData {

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
}

