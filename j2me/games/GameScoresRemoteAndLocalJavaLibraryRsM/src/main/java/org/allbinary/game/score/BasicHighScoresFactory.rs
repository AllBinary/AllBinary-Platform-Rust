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
use crate::org::allbinary::thread::ARunnable::ARunnable;
use crate::org::allbinary::game::BasicHighScoresGameInfoFactory::BasicHighScoresGameInfoFactory;
use crate::org::allbinary::game::GameInfo::GameInfo;
use crate::org::allbinary::game::GameType::GameType;
use crate::org::allbinary::game::GameTypeFactory::GameTypeFactory;
use crate::org::allbinary::game::score::remote::RemoteHighScores::RemoteHighScores;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::java::bool::BooleanFactory::BooleanFactory;
use crate::org::allbinary::logic::system::SoftwareInformation::SoftwareInformation;
use crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface;
use crate::org::allbinary::thread::SecondaryThreadPool::SecondaryThreadPool;
use crate::java::lang::Exception::*;
use super::HighScoresBase::HighScoresBase;
use super::HighScores::HighScores;
use super::HighScoresResultsListener::HighScoresResultsListener;
use super::HighScoresHelper2::HighScoresHelper2;
use super::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface;
use super::ScoreComparator::ScoreComparator;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct BasicHighScoresFactory {
    pub base: HighScoresBase,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>,
    pub softwareInformation: Option<Rc<RefCell<SoftwareInformation>>>,
    pub highScoresArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>>,
    pub TOP: String,
    pub SCORES: String,
    pub PERSONAL_HIGH_SCORES: String,
    pub WORLD_TOP_SCORES: String,
    pub FETCH: String,
}


impl BasicHighScoresFactory {
    

    pub fn new_struct(mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut softwareInformation: Option<Rc<RefCell<SoftwareInformation>>>) -> Self {
        let mut this = Self {
            base: HighScoresBase::new_struct(),
            logUtil: None,
            abeClientInformation: None,
            softwareInformation: None,
            highScoresArray: Vec::new(),
            TOP: String::new(),
            SCORES: String::new(),
            PERSONAL_HIGH_SCORES: String::new(),
            WORLD_TOP_SCORES: String::new(),
            FETCH: String::new(),
        };
        this.logUtil = LogUtil::getInstance();
        this.highScoresArray = vec![None; (2) as usize];
        this.TOP = String::from("Top");
        this.SCORES = String::from("Scores");
        this.PERSONAL_HIGH_SCORES = String::from("Personal Top Scores");
        this.WORLD_TOP_SCORES = String::from("World Top Scores");
        this.FETCH = String::from("fetchHighScores");
        this.abeClientInformation = abeClientInformation.clone();
        this.softwareInformation = softwareInformation.clone();
        this
    }

    pub fn new(mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut softwareInformation: Option<Rc<RefCell<SoftwareInformation>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(abeClientInformation, softwareInformation))))
    }
    

    pub fn fetchHighScores(&mut self, mut gameInfo: Option<Rc<RefCell<GameInfo>>>, mut highScoresResultsListener: Option<Rc<RefCell<dyn HighScoresResultsListener>>>) {
        jcall!(self.logUtil).putF(String::from("Getting Remote/Local HighScores"), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.FETCH.clone());
        self.fetchHighScoresPreload(gameInfo.clone(), highScoresResultsListener.clone(), true);
    }
    

    pub fn fetchHighScoresPreload(&mut self, mut gameInfo: Option<Rc<RefCell<GameInfo>>>, mut highScoresResultsListener: Option<Rc<RefCell<dyn HighScoresResultsListener>>>, mut preload: bool) {
        jcall!(SecondaryThreadPool::getInstance()).runTask(BasicHighScoresFactoryAnonymous1::new(self as *const Self as *mut Self, None, gameInfo.clone(), preload.clone(), highScoresResultsListener.clone()).map(|reference| reference as Rc<RefCell<dyn crate::Runnable>>));
    }
    

    pub fn createHighScoresHelper(&mut self) -> Option<Rc<RefCell<dyn HighScoresHelperBaseInterface>>> {
        return HighScoresHelper2::new().map(|reference| reference as Rc<RefCell<dyn HighScoresHelperBaseInterface>>).map(|reference| reference as Rc<RefCell<dyn HighScoresHelperBaseInterface>>);
    }
    

    pub fn loaded(mut index2: i32) -> bool {
        if index2 >= 0 {
            return true;
        }
        return false;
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


pub struct BasicHighScoresFactoryAnonymous1 {
    pub base: ARunnable,
    pub gameInfo: Option<Rc<RefCell<GameInfo>>>,
    pub preload: bool,
    pub highScoresResultsListener: Option<Rc<RefCell<dyn HighScoresResultsListener>>>,
    pub jouter: *mut BasicHighScoresFactory,
    pub jouter_rc: Option<Rc<RefCell<BasicHighScoresFactory>>>,
}


impl BasicHighScoresFactoryAnonymous1 {
        

        pub fn new_struct(jouter: *mut BasicHighScoresFactory, jouter_rc: Option<Rc<RefCell<BasicHighScoresFactory>>>, mut gameInfo: Option<Rc<RefCell<GameInfo>>>, mut preload: bool, mut highScoresResultsListener: Option<Rc<RefCell<dyn HighScoresResultsListener>>>) -> Self {
            let mut this = Self {
            base: ARunnable::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
            gameInfo: None,
            preload: false,
            highScoresResultsListener: None,
            };
            this.gameInfo = gameInfo.clone();
            this.preload = preload.clone();
            this.highScoresResultsListener = highScoresResultsListener.clone();
            this
        }

        pub fn new(jouter: *mut BasicHighScoresFactory, jouter_rc: Option<Rc<RefCell<BasicHighScoresFactory>>>, mut gameInfo: Option<Rc<RefCell<GameInfo>>>, mut preload: bool, mut highScoresResultsListener: Option<Rc<RefCell<dyn HighScoresResultsListener>>>) -> Option<Rc<RefCell<Self>>> {
            Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone(), gameInfo, preload, highScoresResultsListener))))
        }
        

        pub fn run(&mut self) {
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                jcall!(logUtil).putF(({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), (unsafe { &mut *self.jouter }).FETCH.clone());
                (unsafe { &mut *self.jouter }).highScoresArray[(0) as usize] = RecordStoreHighScores::RecordStoreHighScores::getInstance((unsafe { &mut *self.jouter }).abeClientInformation.clone(), self.gameInfo.clone(), (unsafe { &mut *self.jouter }).TOP.clone(), (unsafe { &mut *self.jouter }).PERSONAL_HIGH_SCORES.clone(), (unsafe { &mut *self.jouter }).SCORES.clone(), ScoreComparator::new(true).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::rms::RecordComparator::RecordComparator>>));
                let mut gameType: Option<Rc<RefCell<GameType>>> = jcall!(self.gameInfo).getGameType();
                let mut gameTypeFactory: Option<Rc<RefCell<GameTypeFactory>>> = GameTypeFactory::getInstance();
                let mut gameInfo2: Option<Rc<RefCell<GameInfo>>> = self.gameInfo.clone();
                if match (&gameType, &({ let java_field = jcall!(gameTypeFactory).SINGLE_PLAYER.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } || match (&gameType, &({ let java_field = jcall!(gameTypeFactory).BOT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    gameInfo2 = { let java_value = (({ let java_field = jcall!(BasicHighScoresGameInfoFactory::getInstance()).SINGLE_PLAYER_SERVER.clone(); java_field })).clone(); java_value }.clone();
                } else if match (&gameType, &({ let java_field = jcall!(gameTypeFactory).MULTI_PLAYER.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    gameInfo2 = { let java_value = (({ let java_field = jcall!(BasicHighScoresGameInfoFactory::getInstance()).MULTI_PLAYER_SERVER.clone(); java_field })).clone(); java_value }.clone();
                }
                (unsafe { &mut *self.jouter }).highScoresArray[(1) as usize] = RemoteHighScores::getInstancePreload((unsafe { &mut *self.jouter }).abeClientInformation.clone(), (unsafe { &mut *self.jouter }).softwareInformation.clone(), gameInfo2.clone(), (unsafe { &mut *self.jouter }).WORLD_TOP_SCORES.clone(), (unsafe { &mut *self.jouter }).SCORES.clone(), ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone(), self.preload.clone());
                jcall!(logUtil).putF(({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).END.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), (unsafe { &mut *self.jouter }).FETCH.clone());
                jcall!(LastFetchHighScoresFactory::LastFetchHighScoresFactory::getInstance()).highScoresArray = (unsafe { &mut *self.jouter }).highScoresArray.clone();
                jcall!(self.highScoresResultsListener).setHighScoresArray((unsafe { &mut *self.jouter }).highScoresArray.clone());
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                jcall!(logUtil).put(({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), (unsafe { &mut *self.jouter }).FETCH.clone(), crate::java_into_object(e.clone()));
                }
            }
        }
}
impl std::ops::Deref for BasicHighScoresFactoryAnonymous1 {
    type Target = ARunnable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BasicHighScoresFactoryAnonymous1 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::thread::ARunnable::ARunnableDyn for BasicHighScoresFactoryAnonymous1 {
    fn as_ARunnable(&self) -> &crate::org::allbinary::thread::ARunnable::ARunnable { &self.base }
    fn as_ARunnable_mut(&mut self) -> &mut crate::org::allbinary::thread::ARunnable::ARunnable { &mut self.base }
}
impl crate::Runnable for BasicHighScoresFactoryAnonymous1 {
    fn run(&mut self) { Self::run(self) }
}


