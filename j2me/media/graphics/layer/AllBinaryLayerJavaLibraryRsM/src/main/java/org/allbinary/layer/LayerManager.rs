// Generated Code Do Not Modify
// package org.allbinary.layer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::TsUtil::TsUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::thread::SynchObject::SynchObject;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::org::allbinary::logic::ABSystemWrapper::ABSystemWrapper;
use crate::java::lang::Exception::*;
use super::LayerManagerLoggingBase::LayerManagerLoggingBase;
use super::AllBinaryLayer::AllBinaryLayer;
use super::Layer::Layer;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct LayerManager {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub systemWrapper: Option<Rc<RefCell<ABSystemWrapper>>>,
    pub tsUtil: Option<Rc<RefCell<TsUtil>>>,
    pub layerManagerLogging: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerManagerLoggingBase::LayerManagerLoggingBaseDyn>>>,
    pub list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub anyType: Option<Rc<RefCell<SynchObject>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of LayerManager
impl crate::java::lang::JavaCycles::JavaTrace for LayerManager {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.systemWrapper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.tsUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.layerManagerLogging, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.list, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.anyType, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.systemWrapper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.tsUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.layerManagerLogging);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.list);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.anyType);
    }
}


impl LayerManager {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut layerManagerLogging: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerManagerLoggingBase::LayerManagerLoggingBaseDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(layerManagerLogging);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut layerManagerLogging: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerManagerLoggingBase::LayerManagerLoggingBaseDyn>>>) {
        let this: &mut Self = self;
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.systemWrapper = ABSystemWrapper::getInstance();
        this.tsUtil = TsUtil::getInstance();
        this.list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this.anyType = SynchObject::new();
        jcall!(this.logUtil).putF(({ let java_field = jcall!(this.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(this.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
        this.layerManagerLogging = layerManagerLogging.clone();
    }

    pub fn new(mut layerManagerLogging: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerManagerLoggingBase::LayerManagerLoggingBaseDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(layerManagerLogging);
        this
    }
    

    pub fn contains(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) -> bool {
        return jcall!(self.list).contains(crate::java::lang::JavaSelf::java_box_reference(layerInterface.clone()));
    }
    

    // throws Exception
    pub fn update(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) {
        let mut had: bool = jcall!(self.list).remove(crate::java::lang::JavaSelf::java_box_reference(layerInterface.clone()));
        if had {
            let mut nextLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> = None;
            let mut size: i32 = jcall!(self.list).size();
            for index in (0..size) {
                nextLayerInterface = { let java_value = ({ let erased = (jcall!(self.list).get(index.clone())).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>) }) }).clone(); java_value };
                if ({ let java_value = jcall!(layerInterface).getZP(); java_value }) > jcall!(nextLayerInterface).getZP() {
                    jcall!(self.list).addAt(index.clone(), crate::java::lang::JavaSelf::java_box_reference(layerInterface.clone()));
                    return;
                }
            }
            jcall!(self.list).add(crate::java::lang::JavaSelf::java_box_reference(layerInterface.clone()));
        }
    }
    

    // throws Exception
    pub fn insert(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) {
        let mut nextLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> = None;
        let mut size: i32 = jcall!(self.list).size();
        for index in (0..size) {
            nextLayerInterface = { let java_value = ({ let erased = (jcall!(self.list).get(index.clone())).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>) }) }).clone(); java_value };
            if ({ let java_value = jcall!(layerInterface).getZP(); java_value }) > jcall!(nextLayerInterface).getZP() {
                { let java_arguments = (layerInterface.clone(), index.clone(),); crate::org::allbinary::layer::LayerManager::LayerManagerDyn::appendAt(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
                return;
            }
        }
        { let java_arguments = (layerInterface.clone(),); crate::org::allbinary::layer::LayerManager::LayerManagerDyn::append(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    // throws Exception
    pub fn append(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) {
        jcall!(self.layerManagerLogging).append(layerInterface.clone());
        jcall!(self.list).add(crate::java::lang::JavaSelf::java_box_reference(layerInterface.clone()));
    }
    

    // throws Exception
    pub fn appendAt(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut index: i32) {
        jcall!(self.layerManagerLogging).appendAt(layerInterface.clone(), index.clone());
        jcall!(self.list).addAt(index.clone(), crate::java::lang::JavaSelf::java_box_reference(layerInterface.clone()));
    }
    

    // throws Exception
    pub fn remove(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) {
        { // synchronized (self.anyType)
            jcall!(self.layerManagerLogging).remove(layerInterface.clone());
            let mut result: bool = jcall!(self.list).remove(crate::java::lang::JavaSelf::java_box_reference(layerInterface.clone()));
            jcall!(self.layerManagerLogging).removeResult(crate::java::lang::JavaSelf::java_self(crate::java::lang::JavaSelf::java_self_address(&*self)), layerInterface.clone(), result.clone());
        }
    }
    

    pub fn getLayerAt(&mut self, mut index: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>> {
        return { let erased = (jcall!(self.list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::layer::Layer::Layer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>) }) };
    }
    

    pub fn getSize(&mut self) -> i32 {
        return jcall!(self.list).size();
    }
    

    // throws Exception
    pub fn cleanup(&mut self) {
        { // synchronized (self.anyType)
            jcall!(self.list).clear();
            jcall!(self.layerManagerLogging).clear();
            jcall!(self.tsUtil).gc();
            jcall!(self.tsUtil).gc();
        }
    }
    

    pub fn paint(&mut self, mut g: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) {
        { // synchronized (self.anyType)
            let mut comp: Option<Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>> = None;
            {
                let mut index: i32 = jcall!(self.list).size();
                while { index -= 1; index } >= 0 {
                comp = { let java_value = ({ let erased = (jcall!(self.list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::layer::Layer::Layer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>) }) }).clone(); java_value };
                if !crate::java::lang::JavaSelf::java_is_null(&(comp)) && jcall!(comp).isVisible() {
                    crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::paint_layer(comp.clone(), g.clone());
                }
                }
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " LayerManager ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
            systemWrapper: None,
            tsUtil: None,
            layerManagerLogging: None,
            list: None,
            anyType: None,
        }
    }
}
pub trait LayerManagerDyn: std::any::Any {
    fn as_LayerManager(&self) -> &LayerManager;
    fn as_LayerManager_mut(&mut self) -> &mut LayerManager;
    fn contains(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) -> bool { LayerManager::contains(self.as_LayerManager_mut(), layerInterface) }
    fn update(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) { LayerManager::update(self.as_LayerManager_mut(), layerInterface) }
    fn insert(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) { LayerManager::insert(self.as_LayerManager_mut(), layerInterface) }
    fn append(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) { LayerManager::append(self.as_LayerManager_mut(), layerInterface) }
    fn appendAt(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut index: i32) { LayerManager::appendAt(self.as_LayerManager_mut(), layerInterface, index) }
    fn remove(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) { LayerManager::remove(self.as_LayerManager_mut(), layerInterface) }
    fn getLayerAt(&mut self, mut index: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>> { LayerManager::getLayerAt(self.as_LayerManager_mut(), index) }
    fn getSize(&mut self) -> i32 { LayerManager::getSize(self.as_LayerManager_mut()) }
    fn cleanup(&mut self) { LayerManager::cleanup(self.as_LayerManager_mut()) }
    fn paint(&mut self, mut g: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { LayerManager::paint(self.as_LayerManager_mut(), g, x, y) }
}
impl LayerManagerDyn for LayerManager {
    fn as_LayerManager(&self) -> &LayerManager { self }
    fn as_LayerManager_mut(&mut self) -> &mut LayerManager { self }
}


