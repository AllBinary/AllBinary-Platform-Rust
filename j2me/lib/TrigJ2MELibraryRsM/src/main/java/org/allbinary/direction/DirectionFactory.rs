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
// package org.allbinary.direction
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonPhoneStrings::CommonPhoneStrings;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use super::Direction::Direction;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct DirectionFactory {
    pub NAME: String,
    pub LEFT: Option<Rc<RefCell<Direction>>>,
    pub RIGHT: Option<Rc<RefCell<Direction>>>,
    pub DOWN: Option<Rc<RefCell<Direction>>>,
    pub UP: Option<Rc<RefCell<Direction>>>,
    pub UP_LEFT: Option<Rc<RefCell<Direction>>>,
    pub UP_RIGHT: Option<Rc<RefCell<Direction>>>,
    pub DOWN_LEFT: Option<Rc<RefCell<Direction>>>,
    pub DOWN_RIGHT: Option<Rc<RefCell<Direction>>>,
    pub NOT_BORDERED_WITH: Option<Rc<RefCell<Direction>>>,
    pub NO_DIRECTION: Option<Rc<RefCell<Direction>>>,
    pub TOP: Option<Rc<RefCell<Direction>>>,
    pub BOTTOM: Option<Rc<RefCell<Direction>>>,
    pub ALL_DIRECTION: Option<Rc<RefCell<Direction>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of DirectionFactory
impl crate::java::lang::JavaCycles::JavaTrace for DirectionFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LEFT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DOWN, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.UP, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.UP_LEFT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.UP_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DOWN_LEFT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DOWN_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NOT_BORDERED_WITH, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NO_DIRECTION, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.TOP, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.BOTTOM, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ALL_DIRECTION, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LEFT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DOWN);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.UP);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.UP_LEFT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.UP_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DOWN_LEFT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DOWN_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NOT_BORDERED_WITH);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NO_DIRECTION);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.TOP);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.BOTTOM);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ALL_DIRECTION);
    }
}

pub static DirectionFactory_instance: crate::JavaStatic<Option<Rc<RefCell<DirectionFactory>>>> = crate::JavaStatic::new(|| DirectionFactory::new());

impl DirectionFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<DirectionFactory>>> {
        return DirectionFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            NAME: String::new(),
            LEFT: None,
            RIGHT: None,
            DOWN: None,
            UP: None,
            UP_LEFT: None,
            UP_RIGHT: None,
            DOWN_LEFT: None,
            DOWN_RIGHT: None,
            NOT_BORDERED_WITH: None,
            NO_DIRECTION: None,
            TOP: None,
            BOTTOM: None,
            ALL_DIRECTION: None,
        };
        this.NAME = String::from("DIRECTION");
        this.LEFT = Direction::new({ let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).LEFT.clone(); java_field }).clone(); java_argument }, String::from("WEST"), 0, 1);
        this.RIGHT = Direction::new({ let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).RIGHT.clone(); java_field }).clone(); java_argument }, String::from("EAST"), 1, 0);
        this.DOWN = Direction::new({ let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).DOWN.clone(); java_field }).clone(); java_argument }, String::from("SOUTH"), 2, 0);
        this.UP = Direction::new({ let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).UP.clone(); java_field }).clone(); java_argument }, String::from("NORTH"), 3, 0);
        this.NOT_BORDERED_WITH = Direction::new(String::from("NOT_BORDERED_WITH"), String::from("NOT_BORDERED_WITH"), 8, 0);
        this.NO_DIRECTION = Direction::new(String::from("NO_DIRECTION"), String::from("NO_DIRECTION"), 9, 0);
        this.TOP = Direction::new(String::from("TOP"), String::from("TOP"), 10, 0);
        this.BOTTOM = Direction::new(String::from("BOTTOM"), String::from("BOTTOM"), 11, 0);
        this.ALL_DIRECTION = Direction::new(String::from("ALL_DIRECTION"), String::from("ALL_DIRECTION"), 12, 0);
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut commonSeps: Option<Rc<RefCell<CommonSeps>>> = CommonSeps::getInstance();
        this.UP_LEFT = { let java_value = (Direction::new(String::from("UP LEFT"), { let java_argument = jcall!(stringBuffer).append({ let java_argument = jcall!(this.UP).getOtherName(); java_argument }).append(({ let java_field = jcall!(commonSeps).SPACE.clone(); java_field }).clone()).append({ let java_argument = jcall!(this.LEFT).getOtherName(); java_argument }).toString(); java_argument }, 4, 0)).clone(); java_value };
        { let java_receiver = stringBuffer.clone(); let java_arguments = (0, jcall!(stringBuffer).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
        this.UP_RIGHT = { let java_value = (Direction::new(String::from("UP RIGHT"), { let java_argument = jcall!(stringBuffer).append({ let java_argument = jcall!(this.UP).getOtherName(); java_argument }).append(({ let java_field = jcall!(commonSeps).SPACE.clone(); java_field }).clone()).append({ let java_argument = jcall!(this.RIGHT).getOtherName(); java_argument }).toString(); java_argument }, 5, 0)).clone(); java_value };
        { let java_receiver = stringBuffer.clone(); let java_arguments = (0, jcall!(stringBuffer).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
        this.DOWN_LEFT = { let java_value = (Direction::new(String::from("DOWN LEFT"), { let java_argument = jcall!(stringBuffer).append({ let java_argument = jcall!(this.DOWN).getOtherName(); java_argument }).append(({ let java_field = jcall!(commonSeps).SPACE.clone(); java_field }).clone()).append({ let java_argument = jcall!(this.LEFT).getOtherName(); java_argument }).toString(); java_argument }, 6, 0)).clone(); java_value };
        { let java_receiver = stringBuffer.clone(); let java_arguments = (0, jcall!(stringBuffer).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
        this.DOWN_RIGHT = { let java_value = (Direction::new(String::from("DOWN RIGHT"), { let java_argument = jcall!(stringBuffer).append({ let java_argument = jcall!(this.DOWN).getOtherName(); java_argument }).append(({ let java_field = jcall!(commonSeps).SPACE.clone(); java_field }).clone()).append({ let java_argument = jcall!(this.RIGHT).getOtherName(); java_argument }).toString(); java_argument }, 7, 0)).clone(); java_value };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            NAME: String::new(),
            LEFT: None,
            RIGHT: None,
            DOWN: None,
            UP: None,
            UP_LEFT: None,
            UP_RIGHT: None,
            DOWN_LEFT: None,
            DOWN_RIGHT: None,
            NOT_BORDERED_WITH: None,
            NO_DIRECTION: None,
            TOP: None,
            BOTTOM: None,
            ALL_DIRECTION: None,
        }
    }
}

