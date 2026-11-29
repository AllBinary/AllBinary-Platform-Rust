// 
// AllBinary Open License Version 1 
// Copyright (c) 2006 AllBinary 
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
// package org.allbinary.game.layer.waypoint.event
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::identification::Group::Group;
use super::WaypointEventHandler::WaypointEventHandler;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct WaypointEventHandlerFactory {
}

pub static WaypointEventHandlerFactory_eventHandlerArray: crate::JavaStatic<Vec<Option<Rc<RefCell<WaypointEventHandler>>>>> = crate::JavaStatic::new(|| vec![WaypointEventHandler::new(), WaypointEventHandler::new(), WaypointEventHandler::new(), WaypointEventHandler::new(), WaypointEventHandler::new(), WaypointEventHandler::new(), WaypointEventHandler::new(), WaypointEventHandler::new(), WaypointEventHandler::new(), WaypointEventHandler::new()]);

impl WaypointEventHandlerFactory {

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
    

    pub fn getInstance(mut groupInterface: Option<Rc<RefCell<Group>>>) -> Option<Rc<RefCell<WaypointEventHandler>>> {
        let mut groupId: i32 = ((jcall!(groupInterface).getGroupId()) as i32);
        return WaypointEventHandlerFactory_eventHandlerArray.with(Clone::clone)[(groupId) as usize].clone();
    }
    

    pub fn removeAll() {
        for index in (0..=(WaypointEventHandlerFactory_eventHandlerArray.with(Clone::clone).len() as i32) - 1).rev() {
            jcall!(WaypointEventHandlerFactory_eventHandlerArray.with(Clone::clone)[(index) as usize]).removeAllListeners();
        }
    }
}

