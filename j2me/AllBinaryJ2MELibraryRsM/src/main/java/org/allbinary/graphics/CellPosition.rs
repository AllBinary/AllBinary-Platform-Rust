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
use crate::org::allbinary::graph::V::V;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonSeps::CommonSeps;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CellPosition {
    pub base: V,
    pub id: i32,
    pub column: i32,
    pub row: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CellPosition
impl crate::java::lang::JavaCycles::JavaTrace for CellPosition {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl CellPosition {
    

    pub fn new_struct(mut column: i32, mut row: i32, mut columns: i32, mut rows: i32) -> Self {
        let mut this = Self {
            base: V::new_struct(),
            id: 0,
            column: 0,
            row: 0,
        };
        this.column = column.clone();
        this.row = row.clone();
        this.id = (row * columns) + column;
        this
    }

    pub fn new(mut column: i32, mut row: i32, mut columns: i32, mut rows: i32) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(column, row, columns, rows)))))
    }
    

    pub fn getColumn(&mut self) -> i32 {
        return self.column.clone();
    }
    

    pub fn getRow(&mut self) -> i32 {
        return self.row.clone();
    }
    

    pub fn toString(&mut self) -> String {
        return CellPosition::toStringColRow({ let java_argument = { let java_arguments = (); crate::org::allbinary::graphics::CellPosition::CellPositionDyn::getColumn(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, { let java_argument = { let java_arguments = (); crate::org::allbinary::graphics::CellPosition::CellPositionDyn::getRow(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument });
    }
    

    pub fn toStringCellPosition(mut basicGeographicMapCellPosition: Option<Rc<RefCell<dyn CellPositionDyn>>>) -> String {
        return CellPosition::toStringColRow({ let java_argument = jcall!(basicGeographicMapCellPosition).getColumn(); java_argument }, { let java_argument = jcall!(basicGeographicMapCellPosition).getRow(); java_argument });
    }
    

    pub fn toStringColRow(mut i_column: i32, mut i_row: i32) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut commonSeps: Option<Rc<RefCell<CommonSeps>>> = CommonSeps::getInstance();
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).PARENTHESIS_OPEN.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint(i_column.clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).COMMA.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint(i_row.clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).PARENTHESIS_CLOSE.clone(); java_field }).clone());
        return jcall!(stringBuffer).toString();
    }
    

    pub fn getId(&mut self) -> i32 {
        return self.id.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " CellPosition V ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graph::V::VDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graph::V::VDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " CellPosition V ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graph::V::VDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graph::V::VDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: V::default_struct(),
            id: 0,
            column: 0,
            row: 0,
        }
    }
}
impl std::ops::Deref for CellPosition {
    type Target = V;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for CellPosition {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait CellPositionDyn: crate::org::allbinary::graph::V::VDyn {
    fn as_CellPosition(&self) -> &CellPosition;
    fn as_CellPosition_mut(&mut self) -> &mut CellPosition;
    fn getColumn(&mut self) -> i32 { CellPosition::getColumn(self.as_CellPosition_mut()) }
    fn getRow(&mut self) -> i32 { CellPosition::getRow(self.as_CellPosition_mut()) }
    fn toString(&mut self) -> String { CellPosition::toString(self.as_CellPosition_mut()) }
}
impl CellPositionDyn for CellPosition {
    fn as_CellPosition(&self) -> &CellPosition { self }
    fn as_CellPosition_mut(&mut self) -> &mut CellPosition { self }
}

impl crate::org::allbinary::graph::V::VDyn for CellPosition {
    fn as_V(&self) -> &crate::org::allbinary::graph::V::V { &self.base }
    fn as_V_mut(&mut self) -> &mut crate::org::allbinary::graph::V::V { &mut self.base }
    fn getId(&mut self) -> i32 { Self::getId(self) }
}


