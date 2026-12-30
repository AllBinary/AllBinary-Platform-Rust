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
// package org.allbinary.input.motion.button
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TouchButtonLocationHelper {
    pub totalColumns: i32,
    pub totalRows: i32,
    pub columnsRemainder: i32,
    pub rowsRemainder: i32,
    pub columnsRemainderHalf: i32,
    pub rowsRemainderHalf: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of TouchButtonLocationHelper
impl crate::java::lang::JavaCycles::JavaTrace for TouchButtonLocationHelper {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl TouchButtonLocationHelper {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            totalColumns: 0,
            totalRows: 0,
            columnsRemainder: 0,
            rowsRemainder: 0,
            columnsRemainderHalf: 0,
            rowsRemainderHalf: 0,
        };
        let mut buttonSize: i32 = ({ let java_field = jcall!(CommonButtons::CommonButtons::getInstance()).STANDARD_BUTTON_SIZE.clone(); java_field }).clone();
        let mut displayInfo: Option<Rc<RefCell<DisplayInfoSingleton>>> = DisplayInfoSingleton::getInstance();
        this.totalColumns = { let java_value = (((((jcall!(displayInfo).getLastWidth()) as f32) / ((buttonSize) as f32)) as f32).round() as i32).clone(); java_value };
        this.totalRows = { let java_value = (((((jcall!(displayInfo).getLastHeight()) as f32) / ((buttonSize) as f32)) as f32).round() as i32).clone(); java_value };
        this.columnsRemainder = { let java_value = (jcall!(displayInfo).getLastWidth() % buttonSize).clone(); java_value };
        this.columnsRemainderHalf = (this.columnsRemainder >> 1);
        this.rowsRemainder = { let java_value = (jcall!(displayInfo).getLastHeight() % buttonSize).clone(); java_value };
        this.rowsRemainderHalf = (this.rowsRemainder >> 1);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getTotalColumns(&mut self) -> i32 {
        return self.totalColumns.clone();
    }
    

    pub fn getTotalRows(&mut self) -> i32 {
        return self.totalRows.clone();
    }
    

    pub fn getColumnsRemainder(&mut self) -> i32 {
        return self.columnsRemainder.clone();
    }
    

    pub fn getRowsRemainder(&mut self) -> i32 {
        return self.rowsRemainder.clone();
    }
    

    pub fn getColumnsRemainderHalf(&mut self) -> i32 {
        return self.columnsRemainderHalf.clone();
    }
    

    pub fn getRowsRemainderHalf(&mut self) -> i32 {
        return self.rowsRemainderHalf.clone();
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(String::from("totalColumns: "));
        jcall!(stringBuffer).appendint(self.totalColumns.clone());
        jcall!(stringBuffer).append(String::from(" totalRows: "));
        jcall!(stringBuffer).appendint(self.totalRows.clone());
        jcall!(stringBuffer).append(String::from(" columnsRemainder: "));
        jcall!(stringBuffer).appendint(self.columnsRemainder.clone());
        jcall!(stringBuffer).append(String::from(" rowsRemainder: "));
        jcall!(stringBuffer).appendint(self.rowsRemainder.clone());
        jcall!(stringBuffer).append(String::from(" columnsRemainderHalf: "));
        jcall!(stringBuffer).appendint(self.columnsRemainderHalf.clone());
        jcall!(stringBuffer).append(String::from(" rowsRemainderHalf: "));
        jcall!(stringBuffer).appendint(self.rowsRemainderHalf.clone());
        return jcall!(stringBuffer).toString();
    }
}

