// 
// AllBinary Open License Version 1 
// Copyright (c) 2025 AllBinary 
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
// package org.allbinary.game.displayable.canvas
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Command::Command;
use crate::javax::microedition::lcdui::CommandListener::CommandListener;
use crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManager;
use crate::java::lang::RuntimeException::*;
use super::AllBinaryGameCanvasInterface::AllBinaryGameCanvasInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct NullAllBinaryGameCanvas {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NullAllBinaryGameCanvas
impl crate::java::lang::JavaCycles::JavaTrace for NullAllBinaryGameCanvas {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static NullAllBinaryGameCanvas_NULL_ALLBINARY_GAME_CANVAS: crate::JavaStatic<Option<Rc<RefCell<NullAllBinaryGameCanvas>>>> = crate::JavaStatic::new(|| NullAllBinaryGameCanvas::new());
impl AllBinaryGameCanvasInterface for NullAllBinaryGameCanvas {
    fn getLayerManager(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>> { Self::getLayerManager(self) }
}
impl crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface for NullAllBinaryGameCanvas {
    fn addCommand(&mut self, mut cmd: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { Self::addCommand(self, cmd) }
    fn getHeight(&mut self) -> i32 { Self::getHeight(self) }
    fn getWidth(&mut self) -> i32 { Self::getWidth(self) }
    fn removeCommand(&mut self, mut cmd: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { Self::removeCommand(self, cmd) }
    fn setCommandListener(&mut self, mut l: Option<Rc<RefCell<dyn CommandListener>>>) { Self::setCommandListener(self, l) }
}

impl NullAllBinaryGameCanvas {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getLayerManager(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>> {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn addCommand(&mut self, mut cmd: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn getHeight(&mut self) -> i32 {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn getWidth(&mut self) -> i32 {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn removeCommand(&mut self, mut cmd: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn setCommandListener(&mut self, mut l: Option<Rc<RefCell<dyn CommandListener>>>) {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn AllBinaryGameCanvasInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn AllBinaryGameCanvasInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvasInterface::AllBinaryGameCanvasInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " NullAllBinaryGameCanvas ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}

