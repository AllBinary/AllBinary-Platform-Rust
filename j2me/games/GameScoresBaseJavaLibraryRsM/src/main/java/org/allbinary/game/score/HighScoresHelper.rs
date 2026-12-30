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
use crate::org::allbinary::util::CircularIndexUtil::CircularIndexUtil;
use super::HighScoresHelperBase::HighScoresHelperBase;
use super::HighScores::HighScores;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct HighScoresHelper {
    pub base: HighScoresHelperBase,
    pub circularIndexUtil: Option<Rc<RefCell<CircularIndexUtil>>>,
    pub lastIndex: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of HighScoresHelper
impl crate::java::lang::JavaCycles::JavaTrace for HighScoresHelper {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.circularIndexUtil, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.circularIndexUtil);
    }
}

impl crate::org::allbinary::game::score::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface for HighScoresHelper {
    fn setSelectedHighScores(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>) { crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBase::setSelectedHighScores(crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn::as_HighScoresHelperBase_mut(self), p1) }
    fn getHighScoresArray(&mut self) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>> { crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBase::getHighScoresArray(crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn::as_HighScoresHelperBase_mut(self)) }
    fn getSelectedHighScores(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> { crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBase::getSelectedHighScores(crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn::as_HighScoresHelperBase_mut(self)) }
}
impl crate::org::allbinary::game::score::HighScoresResultsListener::HighScoresResultsListener for HighScoresHelper {
    fn setHighScoresArray(&mut self, mut highScoresArrayP: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>>) { Self::setHighScoresArray(self, highScoresArrayP) }
}

impl HighScoresHelper {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: HighScoresHelperBase::new_struct(),
            circularIndexUtil: None,
            lastIndex: 0,
        };
        this.circularIndexUtil = CircularIndexUtil::createInstanceAt(0, 0);
        this.lastIndex = -1;
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn setHighScoresArray(&mut self, mut highScoresArrayP: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>>) {
        { let java_arguments = (highScoresArrayP.clone(),); self.base.setHighScoresArray(java_arguments.0) };
        jcall!(self.circularIndexUtil).setSize((self.highScoresArrayP.len() as i32).clone());
    }
    

    pub fn getNextHighScores(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> {
        let mut highScores: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> = self.highScoresArrayP[(jcall!(self.circularIndexUtil).getIndex()) as usize].clone();
        let mut index: i32 = 0;
        while (({ let java_value = jcall!(highScores).as_HighScores_mut().getTotal() < 1; java_value }) || self.lastIndex == jcall!(self.circularIndexUtil).getIndex()) && index < (self.highScoresArrayP.len() as i32) {
            jcall!(self.circularIndexUtil).next();
            highScores = { let java_value = (self.highScoresArrayP[(jcall!(self.circularIndexUtil).getIndex()) as usize]).clone(); java_value }.clone();
            index += 1;
        }
        self.lastIndex = { let java_value = (jcall!(self.circularIndexUtil).getIndex()).clone(); java_value };
        return highScores.clone();
    }
    

    pub fn isAnyHighScores(&mut self) -> bool {
        if (self.highScoresArrayP.len() as i32) < 1 {
            return false;
        }
        let mut anyScores: bool = false;
        let mut highScores: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> = None;
        for index in (0..=(self.highScoresArrayP.len() as i32) - 1).rev() {
            highScores = { let java_value = (self.highScoresArrayP[(index) as usize]).clone(); java_value }.clone();
            if jcall!(highScores).as_HighScores_mut().getTotal() > 0 {
                anyScores = true;
            }
        }
        return anyScores.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::HighScoresResultsListener::HighScoresResultsListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresResultsListener::HighScoresResultsListener>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " HighScoresHelper HighScoresHelperBase ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " HighScoresHelper HighScoresHelperBase ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn>>));
        }
        this
    }
}
impl std::ops::Deref for HighScoresHelper {
    type Target = HighScoresHelperBase;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for HighScoresHelper {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn for HighScoresHelper {
    fn as_HighScoresHelperBase(&self) -> &crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBase { &self.base }
    fn as_HighScoresHelperBase_mut(&mut self) -> &mut crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBase { &mut self.base }
    fn setHighScoresArray(&mut self, mut highScoresArrayP: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>>) { Self::setHighScoresArray(self, highScoresArrayP) }
    fn getNextHighScores(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> { Self::getNextHighScores(self) }
    fn isAnyHighScores(&mut self) -> bool { Self::isAnyHighScores(self) }
}


