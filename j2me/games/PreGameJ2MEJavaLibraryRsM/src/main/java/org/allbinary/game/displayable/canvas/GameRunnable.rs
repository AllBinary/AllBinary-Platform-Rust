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
// package org.allbinary.game.displayable.canvas
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use crate::Runnable;
use super::*;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::java::lang::Thread::*;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameRunnable {
    pub WAIT: i32,
    pub FAST: i32,
    pub waitInMillis: i64,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameRunnable
impl crate::java::lang::JavaCycles::JavaTrace for GameRunnable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

impl Runnable for GameRunnable {
    fn run(&mut self) { Self::run(self) }
}

impl GameRunnable {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            WAIT: 0,
            FAST: 0,
            waitInMillis: 0_i64,
        };
        this.WAIT = 240;
        this.FAST = 60;
        this.waitInMillis = ((this.WAIT) as i64);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn run(&mut self) {
        crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton::processOnReference((DisplayInfoSingleton::getInstance()).clone());
    }
    

    // throws Exception
    pub fn processLoopSleep(&mut self) {
        crate::java::lang::Thread::Thread::sleep((self.waitInMillis.clone()) as i64);
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            WAIT: 0,
            FAST: 0,
            waitInMillis: 0_i64,
        }
    }
}
pub trait GameRunnableDyn: std::any::Any + crate::Runnable {
    fn as_GameRunnable(&self) -> &GameRunnable;
    fn as_GameRunnable_mut(&mut self) -> &mut GameRunnable;
    fn processLoopSleep(&mut self) { GameRunnable::processLoopSleep(self.as_GameRunnable_mut()) }
}
impl GameRunnableDyn for GameRunnable {
    fn as_GameRunnable(&self) -> &GameRunnable { self }
    fn as_GameRunnable_mut(&mut self) -> &mut GameRunnable { self }
}


