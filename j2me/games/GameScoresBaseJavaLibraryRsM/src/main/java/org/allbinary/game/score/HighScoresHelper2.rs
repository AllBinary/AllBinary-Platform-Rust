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

pub struct HighScoresHelper2 {
    pub base: HighScoresHelperBase,
    pub circularIndexUtil: Option<Rc<RefCell<CircularIndexUtil>>>,
    pub selectedHighScores: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of HighScoresHelper2
impl crate::java::lang::JavaCycles::JavaTrace for HighScoresHelper2 {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.circularIndexUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.selectedHighScores, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.circularIndexUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.selectedHighScores);
    }
}

impl crate::org::allbinary::game::score::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface for HighScoresHelper2 {
    fn setSelectedHighScores(&mut self, mut selectedHighScores: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>) { Self::setSelectedHighScores(self, selectedHighScores) }
    fn getHighScoresArray(&mut self) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>> { crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBase::getHighScoresArray(crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn::as_HighScoresHelperBase_mut(self)) }
    fn getSelectedHighScores(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> { Self::getSelectedHighScores(self) }
}
impl crate::org::allbinary::game::score::HighScoresResultsListener::HighScoresResultsListener for HighScoresHelper2 {
    fn setHighScoresArray(&mut self, mut highScoresArrayP: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>>) { Self::setHighScoresArray(self, highScoresArrayP) }
}

impl HighScoresHelper2 {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: HighScoresHelperBase::new_struct(),
            circularIndexUtil: None,
            selectedHighScores: None,
        };
        this.circularIndexUtil = CircularIndexUtil::createInstanceAt(0, 0);
        this.selectedHighScores = NullHighScoresSingletonFactory::NullHighScoresSingletonFactory::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn setSelectedHighScores(&mut self, mut selectedHighScores: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>) {
        self.selectedHighScores = selectedHighScores.clone();
    }
    

    pub fn getSelectedHighScores(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> {
        return self.selectedHighScores.clone();
    }
    

    pub fn setHighScoresArray(&mut self, mut highScoresArrayP: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>>) {
        { let java_arguments = (highScoresArrayP.clone(),); self.base.setHighScoresArray(java_arguments.0) };
        jcall!(self.circularIndexUtil).setSize((self.highScoresArrayP.len() as i32).clone());
        self.selectHighScores();
    }
    

    pub fn selectHighScores(&mut self) {
        if (self.highScoresArrayP.len() as i32) == 0 {
            { let java_arguments = ({ let java_argument = NullHighScoresSingletonFactory::NullHighScoresSingletonFactory::getInstance(); java_argument },); self.setSelectedHighScores(java_arguments.0) };
            return;
        }
        jcall!(self.circularIndexUtil).next();
        let mut highScores: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> = self.highScoresArrayP[(jcall!(self.circularIndexUtil).getIndex()) as usize].clone();
        let mut index: i32 = 0;
        while { let java_arguments = (); crate::org::allbinary::game::score::HighScoresInterface::HighScoresInterface::getTotal(jcall!(highScores)) } < 1 && index < (self.highScoresArrayP.len() as i32) {
            highScores = { let java_value = (self.highScoresArrayP[(jcall!(self.circularIndexUtil).next()) as usize]).clone(); java_value }.clone();
            index += 1;
        }
        self.setSelectedHighScores(highScores.clone());
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::HighScoresResultsListener::HighScoresResultsListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresResultsListener::HighScoresResultsListener>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " HighScoresHelper2 HighScoresHelperBase ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " HighScoresHelper2 HighScoresHelperBase ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn>>));
        }
        this
    }
}
impl std::ops::Deref for HighScoresHelper2 {
    type Target = HighScoresHelperBase;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for HighScoresHelper2 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn for HighScoresHelper2 {
    fn as_HighScoresHelperBase(&self) -> &crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBase { &self.base }
    fn as_HighScoresHelperBase_mut(&mut self) -> &mut crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBase { &mut self.base }
    fn setHighScoresArray(&mut self, mut highScoresArrayP: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>>) { Self::setHighScoresArray(self, highScoresArrayP) }
    fn setSelectedHighScores(&mut self, mut selectedHighScores: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>) { Self::setSelectedHighScores(self, selectedHighScores) }
    fn getSelectedHighScores(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> { Self::getSelectedHighScores(self) }
    fn selectHighScores(&mut self) { Self::selectHighScores(self) }
}


