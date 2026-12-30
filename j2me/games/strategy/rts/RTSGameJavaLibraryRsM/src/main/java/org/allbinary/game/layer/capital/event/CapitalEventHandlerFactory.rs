// 
// AllBinary Open License Version 1 
// Copyright (c) 2003 AllBinary 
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
// package org.allbinary.game.layer.capital.event
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::identification::Group::Group;
use super::CapitalEventHandler::CapitalEventHandler;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CapitalEventHandlerFactory {
}

pub static CapitalEventHandlerFactory_capitalEventHandlerArray: crate::JavaStatic<Vec<Option<Rc<RefCell<CapitalEventHandler>>>>> = crate::JavaStatic::new(|| vec![None; (10) as usize]);

impl CapitalEventHandlerFactory {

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
    

    // Java static initializer: call this once at startup
    pub fn static_init() {
        for index in (0..=(CapitalEventHandlerFactory_capitalEventHandlerArray.with(Clone::clone).len() as i32) - 1).rev() {
            unsafe { (&mut *(CapitalEventHandlerFactory_capitalEventHandlerArray.with(|java_static| java_static as *const _ as usize) as *mut Vec<_>))[(index) as usize] = CapitalEventHandler::new() };
        }
    }
    

    pub fn getInstance(mut groupInterface: Option<Rc<RefCell<Group>>>) -> Option<Rc<RefCell<CapitalEventHandler>>> {
        let mut groupId: i32 = ((jcall!(groupInterface).getGroupId()) as i32);
        return ({ CapitalEventHandlerFactory::java_class_init(); CapitalEventHandlerFactory_capitalEventHandlerArray.with(Clone::clone) })[(groupId) as usize].clone();
    }
    

    pub fn removeAll() {
        for index in (0..=(({ CapitalEventHandlerFactory::java_class_init(); CapitalEventHandlerFactory_capitalEventHandlerArray.with(Clone::clone) }).len() as i32) - 1).rev() {
            { let java_arguments = (); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::removeAllListeners(jcall!(({ CapitalEventHandlerFactory::java_class_init(); CapitalEventHandlerFactory_capitalEventHandlerArray.with(Clone::clone) })[(index) as usize])) };
        }
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }

    // Java class initialization: the static initializers, once
    pub fn java_class_init() {
        thread_local! { static JAVA_CLASS_INITIALIZED: std::cell::Cell<bool> = std::cell::Cell::new(false); }
        if JAVA_CLASS_INITIALIZED.with(|initialized| initialized.replace(true)) { return; }
        Self::static_init();
    }
}

