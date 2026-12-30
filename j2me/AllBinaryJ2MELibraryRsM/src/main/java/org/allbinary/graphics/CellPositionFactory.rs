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
// package org.allbinary.graphics
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::CellPosition::CellPosition;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CellPositionFactory {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub NONE: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub cellPositionArray: Vec<Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>>>,
    pub columns: i32,
    pub rows: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CellPositionFactory
impl crate::java::lang::JavaCycles::JavaTrace for CellPositionFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NONE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.cellPositionArray, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NONE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.cellPositionArray);
    }
}

pub static mut CellPositionFactory_SINGLETON: std::cell::LazyCell<Option<Rc<RefCell<CellPositionFactory>>>> = std::cell::LazyCell::new(|| CellPositionFactory::new());

impl CellPositionFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<CellPositionFactory>>> {
        return unsafe { CellPositionFactory_SINGLETON.clone() }.clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            NONE: None,
            cellPositionArray: Vec::new(),
            columns: 0,
            rows: 0,
        };
        this.logUtil = LogUtil::getInstance();
        this.NONE = CellPosition::new(-1, -1, -1, -1).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>);
        this.cellPositionArray = vec![vec![None; (0) as usize]; (0) as usize];
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn init(&mut self, mut columns: i32, mut rows: i32) {
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(String::from("Init: columns: "));
        jcall!(stringBuffer).appendint(columns.clone());
        jcall!(stringBuffer).append(String::from(" rows: "));
        jcall!(stringBuffer).appendint(rows.clone());
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).INIT.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        self.cellPositionArray = vec![vec![None; (rows) as usize]; (columns) as usize];
        self.columns = columns.clone();
        self.rows = rows.clone();
        for column in (0..columns) {
            for row in (0..rows) {
                self.createInstance(column.clone(), row.clone());
            }
        }
    }
    

    pub fn getInstanceColRow(&mut self, mut i_column: i32, mut i_row: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>> {
        let java_try_result = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            return Some(self.cellPositionArray[(i_column) as usize][(i_row) as usize].clone());
        })) {
            Ok(java_return) => java_return,
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("columns: ")).appendint(self.getColumns()).append(String::from(" rows: ")).appendint(self.getRows()).append(String::from(" col: ")).appendint(i_column.clone()).append(String::from(" row: ")).appendint(i_row.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).GET_INSTANCE.clone(); java_field }).clone(), crate::java_into_object(e.clone()),); jcall!(java_receiver).put(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
            return self.NONE.clone();
            None
            }
        };if let Some(java_return) = java_try_result { return java_return; }unreachable!("try statement")
    }
    

    pub fn createInstance(&mut self, mut i_column: i32, mut i_row: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>> {
        let mut cellPositionCanBeNull: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>> = self.cellPositionArray[(i_column) as usize][(i_row) as usize].clone();
        if cellPositionCanBeNull.is_none() {
            cellPositionCanBeNull = CellPosition::new(i_column.clone(), i_row.clone(), self.columns.clone(), self.rows.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>);
            { let java_index0 = (i_column) as usize; { let java_index = (i_row) as usize; self.cellPositionArray[java_index0][java_index] = cellPositionCanBeNull.clone(); } };
        }
        return cellPositionCanBeNull.clone();
    }
    

    pub fn getColumns(&mut self) -> i32 {
        return self.columns.clone();
    }
    

    pub fn getRows(&mut self) -> i32 {
        return self.rows.clone();
    }
}

