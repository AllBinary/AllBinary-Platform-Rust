// 
// AllBinary Open License Version 1 
// Copyright (c) 2022 AllBinary 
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
// package org.allbinary.thread
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use crate::Runnable;
use super::*;
use crate::java::lang::Thread::*;
use super::RunnableInterface::RunnableInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ABRunnable {
    pub running: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ABRunnable
impl crate::java::lang::JavaCycles::JavaTrace for ABRunnable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

impl RunnableInterface for ABRunnable {
    fn isRunning(&mut self) -> bool { Self::isRunning(self) }
    fn setRunning(&mut self, mut running: bool) { Self::setRunning(self, running) }
    fn setThread(&mut self, mut thread: Option<Rc<RefCell<Thread>>>) { Self::setThread(self, thread) }
}
impl crate::Runnable for ABRunnable {
    fn run(&mut self) { Self::run(self) }
}

impl ABRunnable {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            running: false,
        };
        this.running = false;
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn setThread(&mut self, mut thread: Option<Rc<RefCell<Thread>>>) {
    }
    

    // synchronized
    pub fn isRunning(&mut self) -> bool {
        return self.running.clone();
    }
    

    // synchronized
    pub fn setRunning(&mut self, mut running: bool) {
        self.running = running.clone();
    }
    

    pub fn run(&mut self) {
    }
    

    pub fn getType(&mut self) -> i32 {
        return -1;
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn RunnableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn RunnableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::Runnable>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::Runnable>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::thread::RunnableInterface::RunnableInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ABRunnable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::thread::ABRunnable::ABRunnableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::thread::ABRunnable::ABRunnableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            running: false,
        }
    }
}
pub trait ABRunnableDyn: std::any::Any {
    fn as_ABRunnable(&self) -> &ABRunnable;
    fn as_ABRunnable_mut(&mut self) -> &mut ABRunnable;
    fn setThread(&mut self, mut thread: Option<Rc<RefCell<Thread>>>) { ABRunnable::setThread(self.as_ABRunnable_mut(), thread) }
    fn isRunning(&mut self) -> bool { ABRunnable::isRunning(self.as_ABRunnable_mut()) }
    fn setRunning(&mut self, mut running: bool) { ABRunnable::setRunning(self.as_ABRunnable_mut(), running) }
    fn run(&mut self) { ABRunnable::run(self.as_ABRunnable_mut()) }
    fn getType(&mut self) -> i32 { ABRunnable::getType(self.as_ABRunnable_mut()) }
}
impl ABRunnableDyn for ABRunnable {
    fn as_ABRunnable(&self) -> &ABRunnable { self }
    fn as_ABRunnable_mut(&mut self) -> &mut ABRunnable { self }
}


