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
// package org.allbinary.game.multiplayer.layer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct MultiplayerBehavior {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of MultiplayerBehavior
impl crate::java::lang::JavaCycles::JavaTrace for MultiplayerBehavior {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static MultiplayerBehavior_NULL_MULTIPLAYER_BEHAVIOR: crate::JavaStatic<Option<Rc<RefCell<dyn MultiplayerBehaviorDyn>>>> = crate::JavaStatic::new(|| MultiplayerBehavior::new(({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone()).map(|reference| reference as Rc<RefCell<dyn MultiplayerBehaviorDyn>>));

impl MultiplayerBehavior {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut username: String) -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new(mut username: String) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(username))))
    }
    

    pub fn startTick(&mut self) {
    }
    

    pub fn endTick(&mut self) {
    }
    

    pub fn getApproximateElapsed(&mut self) -> i64 {
        return 0_i64;
    }
}
pub trait MultiplayerBehaviorDyn: std::any::Any {
    fn as_MultiplayerBehavior(&self) -> &MultiplayerBehavior;
    fn as_MultiplayerBehavior_mut(&mut self) -> &mut MultiplayerBehavior;
    fn startTick(&mut self) { MultiplayerBehavior::startTick(self.as_MultiplayerBehavior_mut()) }
    fn endTick(&mut self) { MultiplayerBehavior::endTick(self.as_MultiplayerBehavior_mut()) }
    fn getApproximateElapsed(&mut self) -> i64 { MultiplayerBehavior::getApproximateElapsed(self.as_MultiplayerBehavior_mut()) }
}
impl MultiplayerBehaviorDyn for MultiplayerBehavior {
    fn as_MultiplayerBehavior(&self) -> &MultiplayerBehavior { self }
    fn as_MultiplayerBehavior_mut(&mut self) -> &mut MultiplayerBehavior { self }
}


