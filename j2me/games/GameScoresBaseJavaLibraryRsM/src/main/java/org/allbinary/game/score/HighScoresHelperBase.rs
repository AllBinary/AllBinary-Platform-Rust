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
// package org.allbinary.game.score
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::RuntimeException::*;
use super::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface;
use super::HighScores::HighScores;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct HighScoresHelperBase {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub highScoresArrayP: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of HighScoresHelperBase
impl crate::java::lang::JavaCycles::JavaTrace for HighScoresHelperBase {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.highScoresArrayP, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.highScoresArrayP);
    }
}

impl HighScoresHelperBaseInterface for HighScoresHelperBase {
    fn setSelectedHighScores(&mut self, mut selectedHighScores: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>) { Self::setSelectedHighScores(self, selectedHighScores) }
    fn getHighScoresArray(&mut self) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>> { Self::getHighScoresArray(self) }
    fn getSelectedHighScores(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> { Self::getSelectedHighScores(self) }
}
impl crate::org::allbinary::game::score::HighScoresResultsListener::HighScoresResultsListener for HighScoresHelperBase {
    fn setHighScoresArray(&mut self, mut highScoresArrayP: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>>) { Self::setHighScoresArray(self, highScoresArrayP) }
}

impl HighScoresHelperBase {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            highScoresArrayP: Vec::new(),
        };
        this.logUtil = LogUtil::getInstance();
        this.highScoresArrayP = ({ let java_field = jcall!(LastFetchHighScoresFactory::LastFetchHighScoresFactory::getInstance()).highScoresArray.clone(); java_field }).clone();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn setHighScoresArray(&mut self, mut highScoresArrayP: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>>) {
        if !highScoresArrayP.is_empty() {
            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(commonStrings).START.clone(); java_field }).clone()).appendint((highScoresArrayP.len() as i32).clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setHighScoresArray"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        } else {
            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(self.logUtil).putF(({ let java_field = jcall!(commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setHighScoresArray"));
        }
        self.highScoresArrayP = highScoresArrayP.clone();
    }
    

    pub fn getNextHighScores(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> {
        return NullHighScoresSingletonFactory::NullHighScoresSingletonFactory::getInstance();
    }
    

    pub fn isAnyHighScores(&mut self) -> bool {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn setSelectedHighScores(&mut self, mut selectedHighScores: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>) {
    }
    

    pub fn getSelectedHighScores(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> {
        return NullHighScoresSingletonFactory::NullHighScoresSingletonFactory::getInstance();
    }
    

    pub fn getHighScoresArray(&mut self) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>> {
        return self.highScoresArrayP.clone();
    }
    

    pub fn selectHighScores(&mut self) {
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn HighScoresHelperBaseInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn HighScoresHelperBaseInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::HighScoresResultsListener::HighScoresResultsListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresResultsListener::HighScoresResultsListener>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " HighScoresHelperBase ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            highScoresArrayP: Vec::new(),
        }
    }
}
pub trait HighScoresHelperBaseDyn: std::any::Any {
    fn as_HighScoresHelperBase(&self) -> &HighScoresHelperBase;
    fn as_HighScoresHelperBase_mut(&mut self) -> &mut HighScoresHelperBase;
    fn setHighScoresArray(&mut self, mut highScoresArrayP: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>>) { HighScoresHelperBase::setHighScoresArray(self.as_HighScoresHelperBase_mut(), highScoresArrayP) }
    fn getNextHighScores(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> { HighScoresHelperBase::getNextHighScores(self.as_HighScoresHelperBase_mut()) }
    fn isAnyHighScores(&mut self) -> bool { HighScoresHelperBase::isAnyHighScores(self.as_HighScoresHelperBase_mut()) }
    fn setSelectedHighScores(&mut self, mut selectedHighScores: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>) { HighScoresHelperBase::setSelectedHighScores(self.as_HighScoresHelperBase_mut(), selectedHighScores) }
    fn getSelectedHighScores(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> { HighScoresHelperBase::getSelectedHighScores(self.as_HighScoresHelperBase_mut()) }
    fn getHighScoresArray(&mut self) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>> { HighScoresHelperBase::getHighScoresArray(self.as_HighScoresHelperBase_mut()) }
    fn selectHighScores(&mut self) { HighScoresHelperBase::selectHighScores(self.as_HighScoresHelperBase_mut()) }
}
impl HighScoresHelperBaseDyn for HighScoresHelperBase {
    fn as_HighScoresHelperBase(&self) -> &HighScoresHelperBase { self }
    fn as_HighScoresHelperBase_mut(&mut self) -> &mut HighScoresHelperBase { self }
}


