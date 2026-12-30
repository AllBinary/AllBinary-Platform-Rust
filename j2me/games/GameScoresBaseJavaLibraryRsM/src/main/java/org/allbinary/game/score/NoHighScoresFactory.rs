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
use crate::org::allbinary::game::GameInfo::GameInfo;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use super::HighScoresBase::HighScoresBase;
use super::HighScores::HighScores;
use super::HighScoresResultsListener::HighScoresResultsListener;
use super::HighScoresHelperBase::HighScoresHelperBase;
use super::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct NoHighScoresFactory {
    pub base: HighScoresBase,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub NO_HIGH_SCORES: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NoHighScoresFactory
impl crate::java::lang::JavaCycles::JavaTrace for NoHighScoresFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NO_HIGH_SCORES, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NO_HIGH_SCORES);
    }
}

pub static NoHighScoresFactory_instance: crate::JavaStatic<Option<Rc<RefCell<NoHighScoresFactory>>>> = crate::JavaStatic::new(|| NoHighScoresFactory::new());

impl NoHighScoresFactory {
    

    pub fn getInstance() -> Option<Rc<RefCell<NoHighScoresFactory>>> {
        return NoHighScoresFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: HighScoresBase::new_struct(),
            logUtil: None,
            NO_HIGH_SCORES: Vec::new(),
        };
        this.logUtil = LogUtil::getInstance();
        this.NO_HIGH_SCORES = vec![None; (0) as usize];
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn fetchHighScores(&mut self, mut gameInfo: Option<Rc<RefCell<GameInfo>>>, mut highScoresResultsListener: Option<Rc<RefCell<dyn HighScoresResultsListener>>>) {
        jcall!(self.logUtil).putF(String::from("Getting No HighScores"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("fetchHighScores"));
        jcall!(highScoresResultsListener).setHighScoresArray(self.NO_HIGH_SCORES.clone());
    }
    

    pub fn createHighScoresHelper(&mut self) -> Option<Rc<RefCell<dyn HighScoresHelperBaseInterface>>> {
        return HighScoresHelperBase::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface>>);
    }
    

    pub fn createHighScoresHelperOnReference(mut sharedReceiver: Option<Rc<RefCell<NoHighScoresFactory>>>) -> Option<Rc<RefCell<dyn HighScoresHelperBaseInterface>>> {
        return HighScoresHelperBase::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface>>);
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::HighScoresFactoryInterface::HighScoresFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresFactoryInterface::HighScoresFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " NoHighScoresFactory HighScoresBase ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::HighScoresBase::HighScoresBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresBase::HighScoresBaseDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " NoHighScoresFactory HighScoresBase ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::HighScoresBase::HighScoresBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresBase::HighScoresBaseDyn>>));
        }
        this
    }
}
impl std::ops::Deref for NoHighScoresFactory {
    type Target = HighScoresBase;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NoHighScoresFactory {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::score::HighScoresBase::HighScoresBaseDyn for NoHighScoresFactory {
    fn as_HighScoresBase(&self) -> &crate::org::allbinary::game::score::HighScoresBase::HighScoresBase { &self.base }
    fn as_HighScoresBase_mut(&mut self) -> &mut crate::org::allbinary::game::score::HighScoresBase::HighScoresBase { &mut self.base }
}
impl crate::org::allbinary::game::score::HighScoresFactoryInterface::HighScoresFactoryInterface for NoHighScoresFactory {
    fn fetchHighScores(&mut self, mut gameInfo: Option<Rc<RefCell<GameInfo>>>, mut highScoresResultsListener: Option<Rc<RefCell<dyn HighScoresResultsListener>>>) { Self::fetchHighScores(self, gameInfo, highScoresResultsListener) }
    fn fetchHighScoresPreload(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::game::GameInfo::GameInfo>>>, p2: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresResultsListener::HighScoresResultsListener>>>, p3: bool) { crate::org::allbinary::game::score::HighScoresBase::HighScoresBase::fetchHighScoresPreload(crate::org::allbinary::game::score::HighScoresBase::HighScoresBaseDyn::as_HighScoresBase_mut(self), p1, p2, p3) }
    fn createHighScoresHelper(&mut self) -> Option<Rc<RefCell<dyn HighScoresHelperBaseInterface>>> { Self::createHighScoresHelper(self) }
}


