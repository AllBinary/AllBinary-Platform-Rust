// Generated Code Do Not Modify
// package org.allbinary.game.score
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::GameInfo::GameInfo;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::system::SoftwareInformation::SoftwareInformation;
use crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface;
use crate::java::lang::Exception::*;
use super::HighScoresBase::HighScoresBase;
use super::HighScores::HighScores;
use super::HighScoresResultsListener::HighScoresResultsListener;
use super::ScoreComparator::ScoreComparator;
use super::HighScoresHelper2::HighScoresHelper2;
use super::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicHighScoresFactory {
    pub base: HighScoresBase,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>,
    pub highScoresArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>>,
    pub TOP: String,
    pub SCORES: String,
    pub PERSONAL_HIGH_SCORES: String,
    pub FETCH: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicHighScoresFactory
impl crate::java::lang::JavaCycles::JavaTrace for BasicHighScoresFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.abeClientInformation, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.highScoresArray, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.abeClientInformation);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.highScoresArray);
    }
}


impl BasicHighScoresFactory {
    

    pub fn new_struct(mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut softwareInformation: Option<Rc<RefCell<SoftwareInformation>>>) -> Self {
        let mut this = Self {
            base: HighScoresBase::new_struct(),
            logUtil: None,
            abeClientInformation: None,
            highScoresArray: Vec::new(),
            TOP: String::new(),
            SCORES: String::new(),
            PERSONAL_HIGH_SCORES: String::new(),
            FETCH: String::new(),
        };
        this.logUtil = LogUtil::getInstance();
        this.highScoresArray = vec![None; (1) as usize];
        this.TOP = String::from("Top");
        this.SCORES = String::from("Scores");
        this.PERSONAL_HIGH_SCORES = String::from("Personal Top Scores");
        this.FETCH = String::from("fetchHighScores");
        this.abeClientInformation = abeClientInformation.clone();
        this
    }

    pub fn new(mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut softwareInformation: Option<Rc<RefCell<SoftwareInformation>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(abeClientInformation, softwareInformation)))))
    }
    

    pub fn fetchHighScores(&mut self, mut gameInfo: Option<Rc<RefCell<GameInfo>>>, mut highScoresResultsListener: Option<Rc<RefCell<dyn HighScoresResultsListener>>>) {
        jcall!(self.logUtil).putF(String::from("Getting Local HighScores"), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.FETCH.clone());
        self.fetchHighScoresPreload(gameInfo.clone(), highScoresResultsListener.clone(), true);
    }
    

    pub fn fetchHighScoresPreload(&mut self, mut gameInfo: Option<Rc<RefCell<GameInfo>>>, mut highScoresResultsListener: Option<Rc<RefCell<dyn HighScoresResultsListener>>>, mut preload: bool) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.highScoresArray[(0) as usize] = RecordStoreHighScores::RecordStoreHighScores::getInstance(self.abeClientInformation.clone(), gameInfo.clone(), self.TOP.clone(), self.PERSONAL_HIGH_SCORES.clone(), self.SCORES.clone(), ScoreComparator::new(true).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::rms::RecordComparator::RecordComparator>>));
            jcall!(highScoresResultsListener).setHighScoresArray(self.highScoresArray.clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.FETCH.clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn createHighScoresHelper(&mut self) -> Option<Rc<RefCell<dyn HighScoresHelperBaseInterface>>> {
        return HighScoresHelper2::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface>>);
    }
    

    pub fn loaded(mut index2: i32) -> bool {
        if index2 >= 0 {
            return true;
        }
        return false;
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::HighScoresFactoryInterface::HighScoresFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresFactoryInterface::HighScoresFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BasicHighScoresFactory HighScoresBase ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::HighScoresBase::HighScoresBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresBase::HighScoresBaseDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " BasicHighScoresFactory HighScoresBase ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::score::HighScoresBase::HighScoresBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresBase::HighScoresBaseDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: HighScoresBase::default_struct(),
            logUtil: None,
            abeClientInformation: None,
            highScoresArray: Vec::new(),
            TOP: String::new(),
            SCORES: String::new(),
            PERSONAL_HIGH_SCORES: String::new(),
            FETCH: String::new(),
        }
    }
}
impl std::ops::Deref for BasicHighScoresFactory {
    type Target = HighScoresBase;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BasicHighScoresFactory {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::score::HighScoresBase::HighScoresBaseDyn for BasicHighScoresFactory {
    fn as_HighScoresBase(&self) -> &crate::org::allbinary::game::score::HighScoresBase::HighScoresBase { &self.base }
    fn as_HighScoresBase_mut(&mut self) -> &mut crate::org::allbinary::game::score::HighScoresBase::HighScoresBase { &mut self.base }
}
impl crate::org::allbinary::game::score::HighScoresFactoryInterface::HighScoresFactoryInterface for BasicHighScoresFactory {
    fn fetchHighScores(&mut self, mut gameInfo: Option<Rc<RefCell<GameInfo>>>, mut highScoresResultsListener: Option<Rc<RefCell<dyn HighScoresResultsListener>>>) { Self::fetchHighScores(self, gameInfo, highScoresResultsListener) }
    fn fetchHighScoresPreload(&mut self, mut gameInfo: Option<Rc<RefCell<GameInfo>>>, mut highScoresResultsListener: Option<Rc<RefCell<dyn HighScoresResultsListener>>>, mut preload: bool) { Self::fetchHighScoresPreload(self, gameInfo, highScoresResultsListener, preload) }
    fn createHighScoresHelper(&mut self) -> Option<Rc<RefCell<dyn HighScoresHelperBaseInterface>>> { Self::createHighScoresHelper(self) }
}


