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
use crate::org::allbinary::graphics::CellPosition::CellPosition;
use crate::org::allbinary::graphics::CellPositionFactory::CellPositionFactory;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use super::TouchButtonLocationHelper::TouchButtonLocationHelper;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicTouchButtonCellPositionFactory {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub TOP_RIGHT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub TOP_LEFT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub SECOND_FROM_TOP_LEFT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub SECOND_FROM_TOP_RIGHT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub TOP_SECOND_FROM_LEFT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub TOP_SECOND_FROM_RIGHT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub BOTTOM_RIGHT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub BOTTOM_SECOND_FROM_RIGHT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub SECOND_FROM_BOTTOM_RIGHT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub THIRD_FROM_BOTTOM_RIGHT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub FOURTH_FROM_BOTTOM_RIGHT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub SECOND_FROM_BOTTOM_SECOND_FROM_RIGHT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub SECOND_FROM_BOTTOM_THIRD_FROM_RIGHT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub SECOND_FROM_BOTTOM_FOURTH_FROM_RIGHT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub BOTTOM_THIRD_FROM_RIGHT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub BOTTOM_FOURTH_FROM_RIGHT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub BOTTOM_SECOND_FROM_LEFT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub SECOND_FROM_BOTTOM_LEFT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub THIRD_FROM_BOTTOM_LEFT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub BOTTOM_LEFT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub SECOND_FROM_BOTTOM_SECOND_FROM_LEFT: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicTouchButtonCellPositionFactory
impl crate::java::lang::JavaCycles::JavaTrace for BasicTouchButtonCellPositionFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.TOP_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.TOP_LEFT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SECOND_FROM_TOP_LEFT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SECOND_FROM_TOP_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.TOP_SECOND_FROM_LEFT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.TOP_SECOND_FROM_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.BOTTOM_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.BOTTOM_SECOND_FROM_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SECOND_FROM_BOTTOM_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.THIRD_FROM_BOTTOM_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.FOURTH_FROM_BOTTOM_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SECOND_FROM_BOTTOM_SECOND_FROM_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SECOND_FROM_BOTTOM_THIRD_FROM_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SECOND_FROM_BOTTOM_FOURTH_FROM_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.BOTTOM_THIRD_FROM_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.BOTTOM_FOURTH_FROM_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.BOTTOM_SECOND_FROM_LEFT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SECOND_FROM_BOTTOM_LEFT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.THIRD_FROM_BOTTOM_LEFT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.BOTTOM_LEFT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SECOND_FROM_BOTTOM_SECOND_FROM_LEFT, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.TOP_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.TOP_LEFT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SECOND_FROM_TOP_LEFT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SECOND_FROM_TOP_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.TOP_SECOND_FROM_LEFT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.TOP_SECOND_FROM_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.BOTTOM_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.BOTTOM_SECOND_FROM_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SECOND_FROM_BOTTOM_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.THIRD_FROM_BOTTOM_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.FOURTH_FROM_BOTTOM_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SECOND_FROM_BOTTOM_SECOND_FROM_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SECOND_FROM_BOTTOM_THIRD_FROM_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SECOND_FROM_BOTTOM_FOURTH_FROM_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.BOTTOM_THIRD_FROM_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.BOTTOM_FOURTH_FROM_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.BOTTOM_SECOND_FROM_LEFT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SECOND_FROM_BOTTOM_LEFT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.THIRD_FROM_BOTTOM_LEFT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.BOTTOM_LEFT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SECOND_FROM_BOTTOM_SECOND_FROM_LEFT);
    }
}


impl BasicTouchButtonCellPositionFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct() -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct();
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self) {
        let this: &mut Self = self;
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        jcall!(this.logUtil).putF(({ let java_field = jcall!(this.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(this.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
        let mut touchButtonLocationHelper: Option<Rc<RefCell<TouchButtonLocationHelper>>> = TouchButtonLocationHelper::new();
        let mut cellPositionFactory: Option<Rc<RefCell<CellPositionFactory>>> = CellPositionFactory::getInstance();
        { let java_receiver = cellPositionFactory.clone(); let java_arguments = ({ let java_argument = jcall!(touchButtonLocationHelper).getTotalColumns(); java_argument }, { let java_argument = jcall!(touchButtonLocationHelper).getTotalRows(); java_argument },); jcall!(java_receiver).init(java_arguments.0, java_arguments.1); };
        this.TOP_LEFT = { let java_value = (jcall!(cellPositionFactory).getInstanceColRow(0, 0)).clone(); java_value };
        this.TOP_RIGHT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = (jcall!(touchButtonLocationHelper).getTotalColumns() - 1, 0,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
        this.BOTTOM_LEFT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = (0, jcall!(touchButtonLocationHelper).getTotalRows() - 1,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
        this.BOTTOM_RIGHT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = ({ let java_argument = jcall!(touchButtonLocationHelper).getTotalColumns() - 1; java_argument }, jcall!(touchButtonLocationHelper).getTotalRows() - 1,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
        this.BOTTOM_SECOND_FROM_RIGHT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = ({ let java_argument = jcall!(touchButtonLocationHelper).getTotalColumns() - 2; java_argument }, jcall!(touchButtonLocationHelper).getTotalRows() - 1,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
        this.SECOND_FROM_BOTTOM_RIGHT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = ({ let java_argument = jcall!(touchButtonLocationHelper).getTotalColumns() - 1; java_argument }, jcall!(touchButtonLocationHelper).getTotalRows() - 2,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
        this.SECOND_FROM_BOTTOM_SECOND_FROM_RIGHT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = ({ let java_argument = jcall!(touchButtonLocationHelper).getTotalColumns() - 2; java_argument }, jcall!(touchButtonLocationHelper).getTotalRows() - 2,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
        this.BOTTOM_SECOND_FROM_LEFT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = (1, jcall!(touchButtonLocationHelper).getTotalRows() - 1,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
        this.SECOND_FROM_BOTTOM_LEFT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = (0, jcall!(touchButtonLocationHelper).getTotalRows() - 2,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
        this.SECOND_FROM_BOTTOM_SECOND_FROM_LEFT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = (1, jcall!(touchButtonLocationHelper).getTotalRows() - 2,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
        if jcall!(touchButtonLocationHelper).getTotalRows() > 2 {
            this.SECOND_FROM_TOP_LEFT = { let java_value = (jcall!(cellPositionFactory).getInstanceColRow(0, 1)).clone(); java_value };
            this.SECOND_FROM_TOP_RIGHT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = (jcall!(touchButtonLocationHelper).getTotalColumns() - 1, 1,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
        } else {
            this.SECOND_FROM_TOP_LEFT = { let java_value = (({ let java_field = jcall!(cellPositionFactory).NONE.clone(); java_field })).clone(); java_value }.clone();
            this.SECOND_FROM_TOP_RIGHT = { let java_value = (({ let java_field = jcall!(cellPositionFactory).NONE.clone(); java_field })).clone(); java_value }.clone();
        }
        if jcall!(touchButtonLocationHelper).getTotalRows() >= 4 {
            this.THIRD_FROM_BOTTOM_RIGHT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = ({ let java_argument = jcall!(touchButtonLocationHelper).getTotalColumns() - 1; java_argument }, jcall!(touchButtonLocationHelper).getTotalRows() - 3,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
            this.FOURTH_FROM_BOTTOM_RIGHT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = ({ let java_argument = jcall!(touchButtonLocationHelper).getTotalColumns() - 1; java_argument }, jcall!(touchButtonLocationHelper).getTotalRows() - 4,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
            this.THIRD_FROM_BOTTOM_LEFT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = (0, jcall!(touchButtonLocationHelper).getTotalRows() - 3,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
        } else {
            this.THIRD_FROM_BOTTOM_RIGHT = { let java_value = (({ let java_field = jcall!(cellPositionFactory).NONE.clone(); java_field })).clone(); java_value }.clone();
            this.FOURTH_FROM_BOTTOM_RIGHT = { let java_value = (({ let java_field = jcall!(cellPositionFactory).NONE.clone(); java_field })).clone(); java_value }.clone();
            this.THIRD_FROM_BOTTOM_LEFT = { let java_value = (({ let java_field = jcall!(cellPositionFactory).NONE.clone(); java_field })).clone(); java_value }.clone();
        }
        if jcall!(touchButtonLocationHelper).getTotalColumns() >= 4 {
            this.SECOND_FROM_BOTTOM_THIRD_FROM_RIGHT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = ({ let java_argument = jcall!(touchButtonLocationHelper).getTotalColumns() - 3; java_argument }, jcall!(touchButtonLocationHelper).getTotalRows() - 2,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
            this.SECOND_FROM_BOTTOM_FOURTH_FROM_RIGHT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = ({ let java_argument = jcall!(touchButtonLocationHelper).getTotalColumns() - 4; java_argument }, jcall!(touchButtonLocationHelper).getTotalRows() - 2,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
            this.BOTTOM_THIRD_FROM_RIGHT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = ({ let java_argument = jcall!(touchButtonLocationHelper).getTotalColumns() - 3; java_argument }, jcall!(touchButtonLocationHelper).getTotalRows() - 1,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
            this.BOTTOM_FOURTH_FROM_RIGHT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = ({ let java_argument = jcall!(touchButtonLocationHelper).getTotalColumns() - 4; java_argument }, jcall!(touchButtonLocationHelper).getTotalRows() - 1,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
            this.TOP_SECOND_FROM_LEFT = { let java_value = (jcall!(cellPositionFactory).getInstanceColRow(1, 0)).clone(); java_value };
            this.TOP_SECOND_FROM_RIGHT = { let java_value = ({ let java_receiver = cellPositionFactory.clone(); let java_arguments = (jcall!(touchButtonLocationHelper).getTotalColumns() - 2, 0,); let java_result = jcall!(java_receiver).getInstanceColRow(java_arguments.0, java_arguments.1); java_result }).clone(); java_value };
        } else {
            this.SECOND_FROM_BOTTOM_THIRD_FROM_RIGHT = { let java_value = (({ let java_field = jcall!(cellPositionFactory).NONE.clone(); java_field })).clone(); java_value }.clone();
            this.SECOND_FROM_BOTTOM_FOURTH_FROM_RIGHT = { let java_value = (({ let java_field = jcall!(cellPositionFactory).NONE.clone(); java_field })).clone(); java_value }.clone();
            this.BOTTOM_THIRD_FROM_RIGHT = { let java_value = (({ let java_field = jcall!(cellPositionFactory).NONE.clone(); java_field })).clone(); java_value }.clone();
            this.BOTTOM_FOURTH_FROM_RIGHT = { let java_value = (({ let java_field = jcall!(cellPositionFactory).NONE.clone(); java_field })).clone(); java_value }.clone();
            this.TOP_SECOND_FROM_LEFT = { let java_value = (({ let java_field = jcall!(cellPositionFactory).NONE.clone(); java_field })).clone(); java_value }.clone();
            this.TOP_SECOND_FROM_RIGHT = { let java_value = (({ let java_field = jcall!(cellPositionFactory).NONE.clone(); java_field })).clone(); java_value }.clone();
        }
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct();
        this
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BasicTouchButtonCellPositionFactory ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
            TOP_RIGHT: None,
            TOP_LEFT: None,
            SECOND_FROM_TOP_LEFT: None,
            SECOND_FROM_TOP_RIGHT: None,
            TOP_SECOND_FROM_LEFT: None,
            TOP_SECOND_FROM_RIGHT: None,
            BOTTOM_RIGHT: None,
            BOTTOM_SECOND_FROM_RIGHT: None,
            SECOND_FROM_BOTTOM_RIGHT: None,
            THIRD_FROM_BOTTOM_RIGHT: None,
            FOURTH_FROM_BOTTOM_RIGHT: None,
            SECOND_FROM_BOTTOM_SECOND_FROM_RIGHT: None,
            SECOND_FROM_BOTTOM_THIRD_FROM_RIGHT: None,
            SECOND_FROM_BOTTOM_FOURTH_FROM_RIGHT: None,
            BOTTOM_THIRD_FROM_RIGHT: None,
            BOTTOM_FOURTH_FROM_RIGHT: None,
            BOTTOM_SECOND_FROM_LEFT: None,
            SECOND_FROM_BOTTOM_LEFT: None,
            THIRD_FROM_BOTTOM_LEFT: None,
            BOTTOM_LEFT: None,
            SECOND_FROM_BOTTOM_SECOND_FROM_LEFT: None,
        }
    }
}

