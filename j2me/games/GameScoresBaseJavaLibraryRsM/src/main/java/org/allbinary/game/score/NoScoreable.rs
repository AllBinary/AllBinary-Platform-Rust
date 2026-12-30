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
use super::Scoreable::Scoreable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct NoScoreable {
    pub base: Scoreable,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NoScoreable
impl crate::java::lang::JavaCycles::JavaTrace for NoScoreable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static NoScoreable_SINGLETON: crate::JavaStatic<Option<Rc<RefCell<NoScoreable>>>> = crate::JavaStatic::new(|| NoScoreable::new());

impl NoScoreable {
    

    pub fn getInstance() -> Option<Rc<RefCell<NoScoreable>>> {
        return NoScoreable_SINGLETON.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: Scoreable::new_struct(0),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn addPoints(&mut self, mut points: i32) {
    }
    

    pub fn removePoints(&mut self, mut points: i32) {
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::ScoreableInterface::ScoreableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::ScoreableInterface::ScoreableInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " NoScoreable Scoreable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::Scoreable::ScoreableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::Scoreable::ScoreableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " NoScoreable Scoreable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::Scoreable::ScoreableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::Scoreable::ScoreableDyn>>));
        }
        this
    }
}
impl std::ops::Deref for NoScoreable {
    type Target = Scoreable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NoScoreable {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::score::Scoreable::ScoreableDyn for NoScoreable {
    fn as_Scoreable(&self) -> &crate::org::allbinary::game::score::Scoreable::Scoreable { &self.base }
    fn as_Scoreable_mut(&mut self) -> &mut crate::org::allbinary::game::score::Scoreable::Scoreable { &mut self.base }
}
impl crate::org::allbinary::game::score::ScoreableInterface::ScoreableInterface for NoScoreable {
    fn getPoints(&mut self) -> i32 { crate::org::allbinary::game::score::Scoreable::Scoreable::getPoints(crate::org::allbinary::game::score::Scoreable::ScoreableDyn::as_Scoreable_mut(self)) }
    fn addPoints(&mut self, mut points: i32) { Self::addPoints(self, points) }
    fn removePoints(&mut self, mut points: i32) { Self::removePoints(self, points) }
}


