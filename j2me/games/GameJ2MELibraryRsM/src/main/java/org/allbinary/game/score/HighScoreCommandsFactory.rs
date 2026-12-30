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
// package org.allbinary.game.score
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Command::Command;
use super::HighScoreCommandsBaseFactory::HighScoreCommandsBaseFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct HighScoreCommandsFactory {
    pub base: HighScoreCommandsBaseFactory,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of HighScoreCommandsFactory
impl crate::java::lang::JavaCycles::JavaTrace for HighScoreCommandsFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static HighScoreCommandsFactory_instance: crate::JavaStatic<Option<Rc<RefCell<HighScoreCommandsFactory>>>> = crate::JavaStatic::new(|| HighScoreCommandsFactory::new());

impl HighScoreCommandsFactory {
    

    pub fn getInstance() -> Option<Rc<RefCell<HighScoreCommandsFactory>>> {
        return HighScoreCommandsFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: HighScoreCommandsBaseFactory::new_struct(vec![({ let java_field = jcall!(HighScoreCommands::HighScoreCommands::getInstance()).PERSONAL.clone(); java_field }).clone(), ({ let java_field = jcall!(HighScoreCommands::HighScoreCommands::getInstance()).WORLD.clone(); java_field }).clone()]),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
}
impl std::ops::Deref for HighScoreCommandsFactory {
    type Target = HighScoreCommandsBaseFactory;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for HighScoreCommandsFactory {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::score::HighScoreCommandsBaseFactory::HighScoreCommandsBaseFactoryDyn for HighScoreCommandsFactory {
    fn as_HighScoreCommandsBaseFactory(&self) -> &crate::org::allbinary::game::score::HighScoreCommandsBaseFactory::HighScoreCommandsBaseFactory { &self.base }
    fn as_HighScoreCommandsBaseFactory_mut(&mut self) -> &mut crate::org::allbinary::game::score::HighScoreCommandsBaseFactory::HighScoreCommandsBaseFactory { &mut self.base }
}


