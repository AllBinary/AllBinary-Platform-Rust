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
// package org.allbinary.game.score.displayable
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Command::Command;
use crate::javax::microedition::lcdui::CommandListener::CommandListener;
use crate::org::allbinary::game::GameInfo::GameInfo;
use crate::org::allbinary::game::score::HighScore::HighScore;
use crate::org::allbinary::game::score::HighScoreNamePersistanceSingleton::HighScoreNamePersistanceSingleton;
use crate::org::allbinary::game::score::HighScores::HighScores;
use crate::org::allbinary::game::score::HighScoresFactoryInterface::HighScoresFactoryInterface;
use crate::org::allbinary::game::score::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface;
use crate::org::allbinary::game::score::HighScoresResultsListener::HighScoresResultsListener;
use crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct HighScoreUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub highScoresFactoryInterface: Option<Rc<RefCell<dyn HighScoresFactoryInterface>>>,
    pub highScoresArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>>,
    pub highScore: Option<Rc<RefCell<HighScore>>>,
    pub abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>,
    pub gameInfo: Option<Rc<RefCell<GameInfo>>>,
    pub highScoresHelper: Option<Rc<RefCell<dyn HighScoresHelperBaseInterface>>>,
    pub firstTime: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of HighScoreUtil
impl crate::java::lang::JavaCycles::JavaTrace for HighScoreUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.highScoresFactoryInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.highScoresArray, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.highScore, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.abeClientInformation, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameInfo, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.highScoresHelper, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.highScoresFactoryInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.highScoresArray);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.highScore);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.abeClientInformation);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameInfo);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.highScoresHelper);
    }
}

pub static HighScoreUtil_SUBMIT_TEXTBOX_COMMAND: crate::JavaStatic<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>> = crate::JavaStatic::new(|| Command::new4(String::from("Submit"), { let java_argument = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(); java_argument }, crate::javax::microedition::lcdui::Command::Command_SCREEN.with(Clone::clone).clone(), 1).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>));
impl HighScoresResultsListener for HighScoreUtil {
    fn setHighScoresArray(&mut self, mut highScoresArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>>) { Self::setHighScoresArray(self, highScoresArray) }
}

impl HighScoreUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut highScoresFactoryInterface: Option<Rc<RefCell<dyn HighScoresFactoryInterface>>>, mut highScoresHelper: Option<Rc<RefCell<dyn HighScoresHelperBaseInterface>>>, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut gameInfo: Option<Rc<RefCell<GameInfo>>>, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>, mut name: String, mut highScore: Option<Rc<RefCell<HighScore>>>) -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
            highScoresFactoryInterface: None,
            highScoresArray: Vec::new(),
            highScore: None,
            abeClientInformation: None,
            gameInfo: None,
            highScoresHelper: None,
            firstTime: false,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.firstTime = true;
        this.highScoresFactoryInterface = highScoresFactoryInterface.clone();
        this.highScoresHelper = highScoresHelper.clone();
        this.highScoresArray = { let java_value = (jcall!(this.highScoresHelper).getHighScoresArray()).clone(); java_value };
        this.highScore = highScore.clone();
        this.abeClientInformation = abeClientInformation.clone();
        this.gameInfo = gameInfo.clone();
        this
    }

    pub fn new(mut highScoresFactoryInterface: Option<Rc<RefCell<dyn HighScoresFactoryInterface>>>, mut highScoresHelper: Option<Rc<RefCell<dyn HighScoresHelperBaseInterface>>>, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut gameInfo: Option<Rc<RefCell<GameInfo>>>, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>, mut name: String, mut highScore: Option<Rc<RefCell<HighScore>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(highScoresFactoryInterface, highScoresHelper, abeClientInformation, gameInfo, cmdListener, name, highScore)))))
    }
    

    pub fn setHighScoresArray(&mut self, mut highScoresArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>>>) {
        self.highScoresArray = highScoresArray.clone();
        self.firstTime = false;
        self.saveHighScore();
    }
    

    pub fn update(&mut self, mut name: String) {
        jcall!(HighScoreNamePersistanceSingleton::getInstance()).save(self.abeClientInformation.clone(), self.gameInfo.clone(), name.clone());
        jcall!(self.highScore).setName(name.clone());
    }
    

    pub fn saveHighScore(&mut self) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone()).append({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java::lang::JavaSelf::java_box_reference(self.highScore.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("saveHighScore"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        let mut size: i32 = (self.highScoresArray.len() as i32).clone();
        if self.firstTime && size == 0 {
            jcall!(self.logUtil).putF(String::from("Games canvas did not give us any HighScores"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("saveHighScore"));
            jcall!(self.highScoresFactoryInterface).fetchHighScores(self.gameInfo.clone(), crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::score::HighScoresResultsListener::HighScoresResultsListener>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))));
            return;
        }
        let mut highScores: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> = None;
        let mut highScoresAsString: String = String::new();
        for index in (0..size) {
            highScores = { let java_value = (self.highScoresArray[(index) as usize]).clone(); java_value }.clone();
            { let java_arguments = (self.highScore.clone(),); crate::org::allbinary::game::score::HighScoresInterface::HighScoresInterface::addHighScore(jcall!(highScores), java_arguments.0) };
            highScoresAsString = { let java_value = (jcall!(highScores).as_HighScores_mut().toString()).clone(); java_value };
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("Added/Adding Score: ")).append(highScoresAsString.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("saveHighScore"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        }
        jcall!(self.highScoresHelper).setHighScoresArray(self.highScoresArray.clone());
    }
    

    pub fn submit(&mut self, mut myCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>>) {
        let mut commandListener: Option<Rc<RefCell<dyn CommandListener>>> = jcall!(myCanvas).getCustomCommandListener();
        jcall!(commandListener).commandAction(HighScoreUtil_SUBMIT_TEXTBOX_COMMAND.with(Clone::clone).clone(), myCanvas.clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn HighScoresResultsListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn HighScoresResultsListener>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " HighScoreUtil ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
            highScoresFactoryInterface: None,
            highScoresArray: Vec::new(),
            highScore: None,
            abeClientInformation: None,
            gameInfo: None,
            highScoresHelper: None,
            firstTime: false,
        }
    }
}

