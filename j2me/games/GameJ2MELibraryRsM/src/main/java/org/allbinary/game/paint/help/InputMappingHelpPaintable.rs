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
// package org.allbinary.game.paint.help
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Font::Font;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::game::input::GameKey::GameKey;
use crate::org::allbinary::game::input::GameKeyFactory::GameKeyFactory;
use crate::org::allbinary::game::input::Input::Input;
use crate::org::allbinary::game::input::PlatformInputMappingFactory::PlatformInputMappingFactory;
use crate::org::allbinary::game::input::mapping::GameInputMapping::GameInputMapping;
use crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMapping;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::graphics::color::BasicColorUtil::BasicColorUtil;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use super::HelpPaintable::HelpPaintable;
use super::UpdateMyFontProperties::UpdateMyFontProperties;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct InputMappingHelpPaintable {
    pub base: HelpPaintable,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub commonSeps: Option<Rc<RefCell<CommonSeps>>>,
    pub stringUtil: Option<Rc<RefCell<StringUtil>>>,
    pub basicColorFactory: Option<Rc<RefCell<BasicColorFactory>>>,
    pub NONE: Option<Rc<RefCell<GameKey>>>,
    pub EMPTY_STRING: String,
    pub gameInputMappingArray: Vec<Option<Rc<RefCell<GameInputMapping>>>>,
    pub keyMappingArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>>,
    pub actionBasicColor: Vec<Option<Rc<RefCell<BasicColor>>>>,
    pub inputBasicColorArray: Vec<Vec<Option<Rc<RefCell<BasicColor>>>>>,
    pub selectedBasicColor: Option<Rc<RefCell<BasicColor>>>,
    pub updateMyFontProperties: Option<Rc<RefCell<UpdateMyFontProperties>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of InputMappingHelpPaintable
impl crate::java::lang::JavaCycles::JavaTrace for InputMappingHelpPaintable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonSeps, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.stringUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicColorFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NONE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameInputMappingArray, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.keyMappingArray, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.actionBasicColor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.inputBasicColorArray, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.selectedBasicColor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.updateMyFontProperties, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonSeps);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.stringUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicColorFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NONE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameInputMappingArray);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.keyMappingArray);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.actionBasicColor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.inputBasicColorArray);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.selectedBasicColor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.updateMyFontProperties);
    }
}

pub static InputMappingHelpPaintable_AND: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from(" and "));
pub static InputMappingHelpPaintable_SEP: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from(", "));
pub static InputMappingHelpPaintable_MORE_THAN_TWO_IN_LIST_AND: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from(", and "));

impl InputMappingHelpPaintable {
    

    pub fn new_struct(mut gameInputMappingArray: Vec<Option<Rc<RefCell<GameInputMapping>>>>, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(gameInputMappingArray, backgroundBasicColor, basicColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut gameInputMappingArray: Vec<Option<Rc<RefCell<GameInputMapping>>>>, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        let this: &mut Self = self;
    this.base.init_struct(String::from("Input Mapping"), backgroundBasicColor.clone(), basicColor.clone());
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.commonSeps = CommonSeps::getInstance();
        this.stringUtil = StringUtil::getInstance();
        this.basicColorFactory = BasicColorFactory::getInstance();
        this.NONE = ({ let java_field = jcall!(GameKeyFactory::getInstance()).NONE.clone(); java_field }).clone();
        this.EMPTY_STRING = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        this.keyMappingArray = vec![None; (0) as usize];
        this.actionBasicColor = ({ let java_field = jcall!(BasicColorUtil::getInstance()).ZERO_ARRAY.clone(); java_field }).clone();
        this.inputBasicColorArray = vec![vec![None; (0) as usize]; (0) as usize];
        this.updateMyFontProperties = UpdateMyFontProperties::new();
        // super(...) is in the struct literal above
        this.gameInputMappingArray = gameInputMappingArray.clone();
        { let java_arguments = (this.NONE.clone(), this.NONE.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>),); crate::org::allbinary::game::paint::help::InputMappingHelpPaintable::InputMappingHelpPaintableDyn::update(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::paint::help::InputMappingHelpPaintable::InputMappingHelpPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0, java_arguments.1) };
        if match (&backgroundBasicColor, &({ let java_field = jcall!(this.basicColorFactory).WHITE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } || match (&basicColor, &({ let java_field = jcall!(this.basicColorFactory).WHITE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            this.selectedBasicColor = { let java_value = (({ let java_field = jcall!(this.basicColorFactory).RED.clone(); java_field })).clone(); java_value }.clone();
        } else {
            this.selectedBasicColor = { let java_value = (({ let java_field = jcall!(this.basicColorFactory).WHITE.clone(); java_field })).clone(); java_value }.clone();
        }
    }

    pub fn new(mut gameInputMappingArray: Vec<Option<Rc<RefCell<GameInputMapping>>>>, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(gameInputMappingArray, backgroundBasicColor, basicColor);
        this
    }
    

    pub fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        let mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>> = jcall!(graphics).getFont();
        let mut updateMyFontProperties: Option<Rc<RefCell<UpdateMyFontProperties>>> = UpdateMyFontProperties::new();
        jcall!(updateMyFontProperties).charHeight = crate::javax::microedition::lcdui::Font::Font::getHeightOnReference((font).clone());
        let mut stringMaker: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut inputInfo: Vec<String> = self.inputInfo.clone();
        let mut size: i32 = (inputInfo.len() as i32).clone();
        jcall!(updateMyFontProperties).actionStringArray = vec![String::new(); (size) as usize];
        jcall!(updateMyFontProperties).keymappingBeginWidthArray = vec![0; (size) as usize];
        jcall!(updateMyFontProperties).actionStringDeltaXArray = vec![0; (size) as usize];
        jcall!(updateMyFontProperties).inputDeltaXArray = vec![vec![0; (0) as usize]; (size) as usize];
        jcall!(updateMyFontProperties).sepArray = vec![vec![String::new(); (0) as usize]; (size) as usize];
        jcall!(updateMyFontProperties).sepWidthArray = vec![vec![0; (0) as usize]; (size) as usize];
        let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = None;
        let mut keyMappings: String = String::new();
        let mut actionString: String = String::new();
        let mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>> = None;
        let mut size2: i32 = 0;
        for index in (0..size) {
            list = { let java_value = (self.keyMappingArray[(index) as usize]).clone(); java_value }.clone();
            keyMappings = { let java_arguments = (list.clone(),); crate::org::allbinary::game::paint::help::InputMappingHelpPaintable::InputMappingHelpPaintableDyn::get(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::paint::help::InputMappingHelpPaintable::InputMappingHelpPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            { let java_receiver = stringMaker.clone(); let java_arguments = (0, jcall!(stringMaker).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
            actionString = { let java_value = (jcall!(stringMaker).append(inputInfo[(index) as usize].clone()).append(({ let java_field = jcall!(self.commonSeps).COLON.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.commonSeps).SPACE.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.commonSeps).SPACE.clone(); java_field }).clone()).toString()).clone(); java_value };
            jcall!(updateMyFontProperties).actionStringArray[(index) as usize] = actionString.clone();
            { let java_receiver = stringMaker.clone(); let java_arguments = (0, jcall!(stringMaker).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
            jcall!(updateMyFontProperties).keymappingBeginWidthArray[(index) as usize] = (crate::javax::microedition::lcdui::Font::Font::stringWidthOnReference((font).clone(), { let java_argument = jcall!(stringMaker).append(jcall!(updateMyFontProperties).actionStringArray[(index) as usize].clone()).append(keyMappings.clone()).toString(); java_argument }) >> 1);
            jcall!(updateMyFontProperties).actionStringDeltaXArray[(index) as usize] = crate::javax::microedition::lcdui::Font::Font::stringWidthOnReference((font).clone(), actionString.clone());
            size2 = { let java_value = (jcall!(list).size()).clone(); java_value };
            jcall!(updateMyFontProperties).inputDeltaXArray[(index) as usize] = vec![0; (size2) as usize];
            jcall!(updateMyFontProperties).sepArray[(index) as usize] = vec![String::new(); (size2) as usize];
            jcall!(updateMyFontProperties).sepWidthArray[(index) as usize] = vec![0; (size2) as usize];
            for index2 in (0..size2) {
                input = { let java_value = ({ let erased = (jcall!(list).as_BasicArrayList_mut().objectArray[(index2) as usize]).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::input::Input::Input>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>) }) }).clone(); java_value };
                jcall!(updateMyFontProperties).inputDeltaXArray[(index) as usize][(index2) as usize] = crate::javax::microedition::lcdui::Font::Font::stringWidthOnReference((font).clone(), { let java_argument = jcall!(input).getName(); java_argument });
                jcall!(updateMyFontProperties).sepArray[(index) as usize][(index2) as usize] = self.EMPTY_STRING.clone();
                if index2 + 1 < jcall!(list).size() {
                    if jcall!(list).size() == 2 {
                        jcall!(updateMyFontProperties).sepArray[(index) as usize][(index2) as usize] = { let java_value = (InputMappingHelpPaintable_AND.with(Clone::clone)).clone(); java_value }.clone();
                    } else {
                        if index2 + 2 == jcall!(list).size() {
                            jcall!(updateMyFontProperties).sepArray[(index) as usize][(index2) as usize] = { let java_value = (InputMappingHelpPaintable_MORE_THAN_TWO_IN_LIST_AND.with(Clone::clone)).clone(); java_value }.clone();
                        } else {
                            jcall!(updateMyFontProperties).sepArray[(index) as usize][(index2) as usize] = { let java_value = (InputMappingHelpPaintable_SEP.with(Clone::clone)).clone(); java_value }.clone();
                        }
                    }
                }
                if jcall!(updateMyFontProperties).sepArray[(index) as usize][(index2) as usize] != self.EMPTY_STRING {
                    jcall!(updateMyFontProperties).sepWidthArray[(index) as usize][(index2) as usize] = crate::javax::microedition::lcdui::Font::Font::stringWidthOnReference((font).clone(), jcall!(updateMyFontProperties).sepArray[(index) as usize][(index2) as usize].clone());
                }
            }
        }
        self.updateMyFontProperties = updateMyFontProperties.clone();
        { let java_arguments = (graphics.clone(),); self.base.updateMeasurement(java_arguments.0) };
    }
    

    pub fn update(&mut self, mut selectedGameKey: Option<Rc<RefCell<GameKey>>>, mut selectedInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) {
        let mut stringMaker: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(stringMaker).append(({ let java_field = jcall!(CommonLabels::getInstance()).START_LABEL.clone(); java_field }).clone()).append(String::from("selected GameKey: ")).append({ let java_argument = jcall!(self.stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(selectedGameKey.clone())); java_argument }).append(String::from(" Input: ")).append({ let java_argument = jcall!(self.stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(selectedInput.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).UPDATE.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        let mut gameKeyMapping: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>>> = jcall!(PlatformInputMappingFactory::getInstance()).getPersistentInputMappingInstance();
        let mut size: i32 = (self.gameInputMappingArray.len() as i32).clone();
        let mut keyInfo: Vec<String> = vec![String::new(); (size) as usize];
        let mut keyMappingArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>> = vec![None; (size) as usize];
        let mut actionBasicColor: Vec<Option<Rc<RefCell<BasicColor>>>> = vec![None; (size) as usize];
        let mut inputBasicColorArray: Vec<Vec<Option<Rc<RefCell<BasicColor>>>>> = vec![Vec::new(); (size) as usize];
        let mut gameInputMapping: Option<Rc<RefCell<GameInputMapping>>> = None;
        let mut gameKey: Option<Rc<RefCell<GameKey>>> = None;
        let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = None;
        for index in (0..size) {
            gameInputMapping = { let java_value = (self.gameInputMappingArray[(index) as usize]).clone(); java_value }.clone();
            gameKey = { let java_value = (jcall!(gameInputMapping).getGameKey()).clone(); java_value };
            list = { let java_value = (jcall!({ let receiver = jcall!(gameKeyMapping).getInputMapping(); receiver }).getMappedInput(gameKey.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>))).clone(); java_value };
            let mut size2: i32 = jcall!(list).size();
            inputBasicColorArray[(index) as usize] = vec![None; (size2) as usize];
            for index2 in (0..size2) {
                inputBasicColorArray[(index) as usize][(index2) as usize] = { let java_value = (self.basicColor).clone(); java_value }.clone();
            }
            if match (&gameKey, &selectedGameKey) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                { let java_receiver = stringMaker.clone(); let java_arguments = (0, jcall!(stringMaker).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
                { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(stringMaker).append(String::from("Found: selected GameKey: ")).append({ let java_argument = jcall!(self.stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(selectedGameKey.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).UPDATE.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
                actionBasicColor[(index) as usize] = self.selectedBasicColor.clone();
                let mut indexOfSelectedInput: i32 = jcall!(list).indexOf(crate::java::lang::JavaSelf::java_box_reference(selectedInput.clone()));
                if indexOfSelectedInput >= 0 {
                    { let java_receiver = stringMaker.clone(); let java_arguments = (0, jcall!(stringMaker).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
                    { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(stringMaker).append(String::from("Found: selected Input: ")).append({ let java_argument = jcall!(self.stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(selectedInput.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).UPDATE.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
                    inputBasicColorArray[(index) as usize][(indexOfSelectedInput) as usize] = self.selectedBasicColor.clone();
                }
            } else {
                actionBasicColor[(index) as usize] = { let java_value = (self.basicColor).clone(); java_value }.clone();
            }
            keyInfo[(index) as usize] = jcall!(gameInputMapping).getName();
            keyMappingArray[(index) as usize] = list.clone();
        }
        self.keyMappingArray = keyMappingArray.clone();
        self.actionBasicColor = actionBasicColor.clone();
        self.inputBasicColorArray = inputBasicColorArray.clone();
        { let java_arguments = (keyInfo.clone(),); self.base.setInputInfoP(java_arguments.0) };
        self.myFontProcessor = { let java_value = (self.updateMyFontProcessor).clone(); java_value }.clone();
    }
    

    pub fn get(&mut self, mut keyList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut key: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>> = None;
        let mut size: i32 = jcall!(keyList).size();
        for index in (0..size) {
            key = { let java_value = ({ let erased = (jcall!(keyList).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::input::Input::Input>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>) }) }).clone(); java_value };
            { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(key).getName(); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
            if index + 1 < jcall!(keyList).size() {
                if jcall!(keyList).size() == 2 {
                    jcall!(stringBuffer).append(InputMappingHelpPaintable_AND.with(Clone::clone).clone());
                } else {
                    if index + 2 == jcall!(keyList).size() {
                        jcall!(stringBuffer).append(InputMappingHelpPaintable_MORE_THAN_TWO_IN_LIST_AND.with(Clone::clone).clone());
                    } else {
                        jcall!(stringBuffer).append(InputMappingHelpPaintable_SEP.with(Clone::clone).clone());
                    }
                }
            }
        }
        return jcall!(stringBuffer).toString();
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { if self.myFontProcessor.as_ref().is_some_and(|current| { let processor = current.borrow(); let any: &dyn std::any::Any = &*processor; any.downcast_ref::<crate::org::allbinary::graphics::font::UpdateMyFontProcessor::UpdateMyFontProcessor>().and_then(|p| p.updateMeasurementProcessor.as_ref()).is_some_and(|target| crate::java::lang::JavaSelf::java_self_object_address(target.as_ptr() as *const () as usize) == crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))) }) { self.updateMeasurement(graphics.clone()); } else { jcall!(self.myFontProcessor).process(graphics.clone()); } };
        let mut halfWidth: i32 = jcall!(self.displayInfo).getLastHalfWidth();
        { let java_receiver = graphics.clone(); let java_arguments = (jcall!(self.basicColor).intValue(),); jcall!(java_receiver).setColor(java_arguments.0); };
        jcall!(graphics).drawString(self.title.clone(), halfWidth - self.titleBeginWidth, ({ let java_field = jcall!(self.updateMyFontProperties).charHeight.clone(); java_field }).clone(), self.anchor.clone());
        let mut inputInfo: Vec<String> = self.inputInfo.clone();
        let mut size: i32 = (inputInfo.len() as i32).clone();
        let mut y: i32 = 0;
        let mut deltaX: i32 = 0;
        let mut size2: i32 = 0;
        let mut actionString: String = String::new();
        let mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>> = None;
        let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = None;
        let mut sep: String = String::new();
        let mut beginWidth: i32 = 0;
        for index in (0..size) {
            y = { let java_value = ((index + 3) * ({ let java_field = jcall!(self.updateMyFontProperties).charHeight.clone(); java_field })).clone(); java_value };
            deltaX = 0;
            list = { let java_value = (self.keyMappingArray[(index) as usize]).clone(); java_value }.clone();
            size2 = { let java_value = (jcall!(list).size()).clone(); java_value };
            beginWidth = { let java_value = (jcall!(self.updateMyFontProperties).keymappingBeginWidthArray[(index) as usize]).clone(); java_value }.clone();
            { let java_receiver = graphics.clone(); let java_arguments = (jcall!(self.actionBasicColor[(index) as usize]).intValue(),); jcall!(java_receiver).setColor(java_arguments.0); };
            actionString = { let java_value = (jcall!(self.updateMyFontProperties).actionStringArray[(index) as usize]).clone(); java_value }.clone();
            jcall!(graphics).drawString(actionString.clone(), halfWidth - beginWidth + deltaX, y.clone(), self.anchor.clone());
            deltaX += jcall!(self.updateMyFontProperties).actionStringDeltaXArray[(index) as usize].clone();
            for index2 in (0..size2) {
                input = { let java_value = ({ let erased = (jcall!(list).as_BasicArrayList_mut().objectArray[(index2) as usize]).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::input::Input::Input>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>) }) }).clone(); java_value };
                { let java_receiver = graphics.clone(); let java_arguments = (jcall!(self.inputBasicColorArray[(index) as usize][(index2) as usize]).intValue(),); jcall!(java_receiver).setColor(java_arguments.0); };
                { let java_receiver = graphics.clone(); let java_arguments = ({ let java_argument = jcall!(input).getName(); java_argument }, halfWidth - beginWidth + deltaX, y.clone(), self.anchor.clone(),); jcall!(java_receiver).drawString(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
                deltaX += jcall!(self.updateMyFontProperties).inputDeltaXArray[(index) as usize][(index2) as usize].clone();
                sep = { let java_value = (jcall!(self.updateMyFontProperties).sepArray[(index) as usize][(index2) as usize]).clone(); java_value }.clone();
                { let java_receiver = graphics.clone(); let java_arguments = (jcall!(self.basicColor).intValue(),); jcall!(java_receiver).setColor(java_arguments.0); };
                jcall!(graphics).drawString(sep.clone(), halfWidth - beginWidth + deltaX, y.clone(), self.anchor.clone());
                deltaX += jcall!(self.updateMyFontProperties).sepWidthArray[(index) as usize][(index2) as usize].clone();
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " InputMappingHelpPaintable HelpPaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::paint::help::InputMappingHelpPaintable::InputMappingHelpPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::paint::help::InputMappingHelpPaintable::InputMappingHelpPaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::paint::help::HelpPaintable::HelpPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::paint::help::HelpPaintable::HelpPaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " InputMappingHelpPaintable HelpPaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::paint::help::HelpPaintable::HelpPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::paint::help::HelpPaintable::HelpPaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " InputMappingHelpPaintable HelpPaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: HelpPaintable::default_struct(),
            logUtil: None,
            commonStrings: None,
            commonSeps: None,
            stringUtil: None,
            basicColorFactory: None,
            NONE: None,
            EMPTY_STRING: String::new(),
            gameInputMappingArray: Vec::new(),
            keyMappingArray: Vec::new(),
            actionBasicColor: Vec::new(),
            inputBasicColorArray: Vec::new(),
            selectedBasicColor: None,
            updateMyFontProperties: None,
        }
    }
}
impl std::ops::Deref for InputMappingHelpPaintable {
    type Target = HelpPaintable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for InputMappingHelpPaintable {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait InputMappingHelpPaintableDyn: crate::org::allbinary::game::paint::help::HelpPaintable::HelpPaintableDyn {
    fn as_InputMappingHelpPaintable(&self) -> &InputMappingHelpPaintable;
    fn as_InputMappingHelpPaintable_mut(&mut self) -> &mut InputMappingHelpPaintable;
    fn update(&mut self, mut selectedGameKey: Option<Rc<RefCell<GameKey>>>, mut selectedInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) { InputMappingHelpPaintable::update(self.as_InputMappingHelpPaintable_mut(), selectedGameKey, selectedInput) }
    fn get(&mut self, mut keyList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> String { InputMappingHelpPaintable::get(self.as_InputMappingHelpPaintable_mut(), keyList) }
}
impl InputMappingHelpPaintableDyn for InputMappingHelpPaintable {
    fn as_InputMappingHelpPaintable(&self) -> &InputMappingHelpPaintable { self }
    fn as_InputMappingHelpPaintable_mut(&mut self) -> &mut InputMappingHelpPaintable { self }
}

impl crate::org::allbinary::game::paint::help::HelpPaintable::HelpPaintableDyn for InputMappingHelpPaintable {
    fn as_HelpPaintable(&self) -> &crate::org::allbinary::game::paint::help::HelpPaintable::HelpPaintable { &self.base }
    fn as_HelpPaintable_mut(&mut self) -> &mut crate::org::allbinary::game::paint::help::HelpPaintable::HelpPaintable { &mut self.base }
}
impl crate::org::allbinary::graphics::paint::Paintable::PaintableDyn for InputMappingHelpPaintable {
    fn as_Paintable(&self) -> &crate::org::allbinary::graphics::paint::Paintable::Paintable { &self.base.base }
    fn as_Paintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::Paintable::Paintable { &mut self.base.base }
}
impl crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface for InputMappingHelpPaintable {
    fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::updateMeasurement(self, graphics) }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for InputMappingHelpPaintable {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::paint::Paintable::Paintable::paintThreed(crate::org::allbinary::graphics::paint::Paintable::PaintableDyn::as_Paintable_mut(self), p1) }
}


