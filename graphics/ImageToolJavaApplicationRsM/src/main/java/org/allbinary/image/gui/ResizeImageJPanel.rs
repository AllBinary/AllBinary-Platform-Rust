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
// package org.allbinary.image.gui
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::java::awt::image::BufferedImage::BufferedImage;
// use crate::java::awt::image::Raster::Raster;
use crate::java::io::File::File;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::io::file::FileWrapperUtil::FileWrapperUtil;
use crate::org::allbinary::media::image::ImagePersistanceUtil::ImagePersistanceUtil;
use crate::org::allbinary::media::image::ImageProcessorInput::ImageProcessorInput;
use crate::org::allbinary::media::image::ImageProcessorInputCompositeInterface::ImageProcessorInputCompositeInterface;
use crate::org::allbinary::media::image::ImageUtil::ImageUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
// use crate::java::awt::Dimension::Dimension;
// use crate::java::awt::event::ActionEvent::ActionEvent;
// use crate::java::awt::event::ActionListener::ActionListener;
// use crate::javax::swing::DefaultComboBoxModel::DefaultComboBoxModel;
// use crate::javax::swing::GroupLayout::GroupLayout;
// use crate::javax::swing::JButton::JButton;
// use crate::javax::swing::JComboBox::JComboBox;
// use crate::javax::swing::JLabel::JLabel;
// use crate::javax::swing::JPanel::JPanel;
// use crate::javax::swing::JTextField::JTextField;
// use crate::javax::swing::LayoutStyle::LayoutStyle;
use crate::java::lang::Thread::*;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ResizeImageJPanel {
    pub base: JPanel,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>,
    pub aboveJButton: Option<Rc<RefCell<JButton>>>,
    pub adjustFor16AboveJButton: Option<Rc<RefCell<JButton>>>,
    pub adjustFor16BelowJButton: Option<Rc<RefCell<JButton>>>,
    pub floatPercentJTextField: Option<Rc<RefCell<JTextField>>>,
    pub jComboBox1: Option<Rc<RefCell<JComboBox<String>>>>,
    pub jLabel1: Option<Rc<RefCell<JLabel>>>,
    pub jLabel2: Option<Rc<RefCell<JLabel>>>,
    pub jLabel3: Option<Rc<RefCell<JLabel>>>,
    pub jTextField1: Option<Rc<RefCell<JTextField>>>,
    pub jTextField2: Option<Rc<RefCell<JTextField>>>,
    pub updateJButton: Option<Rc<RefCell<JButton>>>,
}

impl ImageProcessorInputCompositeInterface for ResizeImageJPanel {
    fn getImageProcessorInput(&mut self) -> Option<Rc<RefCell<ImageProcessorInput>>> { Self::getImageProcessorInput(self) }
    fn setImageProcessorInput(&mut self, mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>) { Self::setImageProcessorInput(self, imageProcessorInput) }
}

impl ResizeImageJPanel {
    

    pub fn new_struct(mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>) -> Self {
        let mut this = Self {
            base: JPanel::new_struct(),
            logUtil: None,
            commonStrings: None,
            imageProcessorInput: None,
            aboveJButton: None,
            adjustFor16AboveJButton: None,
            adjustFor16BelowJButton: None,
            floatPercentJTextField: None,
            jComboBox1: None,
            jLabel1: None,
            jLabel2: None,
            jLabel3: None,
            jTextField1: None,
            jTextField2: None,
            updateJButton: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        // super(...) is in the struct literal above
        this.initComponents();
        this.imageProcessorInput = imageProcessorInput.clone();
        let mut numberStringArray: Vec<String> = vec![String::new(); (101) as usize];
        numberStringArray[(0) as usize] = (-1).to_string();
        for index in (1..100) {
            numberStringArray[(index) as usize] = (index.clone()).to_string();
        }
        jcall!(this.jComboBox1).setModel(DefaultComboBoxModel::new(numberStringArray.clone()));
        let mut araster: Option<Rc<RefCell<Raster>>> = jcall!(jcall!(this.imageProcessorInput).getBufferedImageArray()[(0) as usize]).getAlphaRaster();
        if araster.is_none() {
            println!("{}", String::from("there is no Alpha channel!!!!!!!!!"));
        } else {
            println!("{}", String::from("Alpha channel found !"));
        }
        this
    }

    pub fn new(mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(imageProcessorInput))))
    }
    

    pub fn process(&mut self) {
        jcall!(ResizeImageJPanelAnonymous8::new(self as *const Self as *mut Self, None)).start();
    }
    

    pub fn update(&mut self) {
        jcall!(ResizeImageJPanelAnonymous7::new(self as *const Self as *mut Self, None)).start();
    }
    

    pub fn updateFor16Above(&mut self) {
        jcall!(ResizeImageJPanelAnonymous6::new(self as *const Self as *mut Self, None)).start();
    }
    

    pub fn updateFor16Below(&mut self) {
        jcall!(ResizeImageJPanelAnonymous5::new(self as *const Self as *mut Self, None)).start();
    }
    

    pub fn getImageProcessorInput(&mut self) -> Option<Rc<RefCell<ImageProcessorInput>>> {
        return self.imageProcessorInput.clone();
    }
    

    pub fn setImageProcessorInput(&mut self, mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>) {
        self.imageProcessorInput = imageProcessorInput.clone();
    }
    

    pub fn initComponents(&mut self) {
        self.jLabel1 = JLabel::new();
        self.jComboBox1 = JComboBox::new();
        self.aboveJButton = JButton::new();
        self.jTextField1 = JTextField::new();
        self.jLabel2 = JLabel::new();
        self.jLabel3 = JLabel::new();
        self.jTextField2 = JTextField::new();
        self.updateJButton = JButton::new();
        self.floatPercentJTextField = JTextField::new();
        self.adjustFor16AboveJButton = JButton::new();
        self.adjustFor16BelowJButton = JButton::new();
        jcall!(self.jLabel1).setText(String::from("Percent:"));
        jcall!(self.jComboBox1).setModel(DefaultComboBoxModel::new(vec![String::from("Item 1"), String::from("Item 2"), String::from("Item 3"), String::from("Item 4")]));
        jcall!(self.aboveJButton).setText(String::from("Process"));
        jcall!(self.aboveJButton).addActionListener(ResizeImageJPanelAnonymous4::new(self as *const Self as *mut Self, None));
        jcall!(self.jLabel2).setText(String::from("Width:"));
        jcall!(self.jLabel3).setText(String::from("Height:"));
        jcall!(self.updateJButton).setText(String::from("Update"));
        jcall!(self.updateJButton).addActionListener(ResizeImageJPanelAnonymous3::new(self as *const Self as *mut Self, None));
        jcall!(self.floatPercentJTextField).setText(String::from("-1.000000"));
        jcall!(self.floatPercentJTextField).setMinimumSize(Dimension::new(120, 22));
        jcall!(self.adjustFor16AboveJButton).setText(String::from("Adjust for 16 Above"));
        jcall!(self.adjustFor16AboveJButton).addActionListener(ResizeImageJPanelAnonymous2::new(self as *const Self as *mut Self, None));
        jcall!(self.adjustFor16BelowJButton).setText(String::from("Adjust for 16 Below"));
        jcall!(self.adjustFor16BelowJButton).addActionListener(ResizeImageJPanelAnonymous1::new(self as *const Self as *mut Self, None));
        let mut layout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(None /* Java this: a &mut self method has no Rc of itself */);
        self.setLayout(layout.clone());
        jcall!(layout).setHorizontalGroup(jcall!(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(layout).createSequentialGroup()).addContainerGap()).addGroup(jcall!(jcall!(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addComponent(self.jLabel1.clone())).addComponent(self.jLabel2.clone())).addComponent(self.jLabel3.clone()))).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone(), false)).addComponent(self.jComboBox1.clone(), 0, unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), i16::MAX.clone())).addComponent(self.jTextField1.clone())).addComponent(self.jTextField2.clone()))).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).UNRELATED.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addComponent(self.floatPercentJTextField.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone())).addComponent(self.adjustFor16AboveJButton.clone())).addComponent(self.adjustFor16BelowJButton.clone()))).addContainerGap(unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), i16::MAX.clone()))).addGroup(jcall!(jcall!(jcall!(jcall!(jcall!(layout).createSequentialGroup()).addComponent(self.updateJButton.clone())).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addComponent(self.aboveJButton.clone())).addGap(0, 250, i16::MAX.clone())));
        jcall!(layout).setVerticalGroup(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).LEADING.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(layout).createSequentialGroup()).addContainerGap()).addGroup(jcall!(jcall!(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).BASELINE.clone(); java_field }).clone())).addComponent(self.jLabel1.clone())).addComponent(self.jComboBox1.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone())).addComponent(self.floatPercentJTextField.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone()))).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).BASELINE.clone(); java_field }).clone())).addComponent(self.jTextField1.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone())).addComponent(self.jLabel2.clone())).addComponent(self.adjustFor16AboveJButton.clone()))).addPreferredGap(({ let java_field = jcall!(unsafe { crate::javax::swing::LayoutStyle::LayoutStyle_ComponentPlacement.clone() }).RELATED.clone(); java_field }).clone())).addGroup(jcall!(jcall!(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).BASELINE.clone(); java_field }).clone())).addComponent(self.jLabel3.clone())).addComponent(self.jTextField2.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_DEFAULT_SIZE.clone() }.clone(), unsafe { crate::javax::swing::GroupLayout::GroupLayout_PREFERRED_SIZE.clone() }.clone())).addComponent(self.adjustFor16BelowJButton.clone()))).addGap(18, 18, 18)).addGroup(jcall!(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(unsafe { crate::javax::swing::GroupLayout::GroupLayout_Alignment.clone() }).BASELINE.clone(); java_field }).clone())).addComponent(self.aboveJButton.clone())).addComponent(self.updateJButton.clone()))).addContainerGap(175, i16::MAX.clone())));
    }
    

    pub fn aboveJButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        self.process();
    }
    

    pub fn updateJButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        self.update();
    }
    

    pub fn adjustFor16AboveJButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        self.updateFor16Above();
    }
    

    pub fn adjustFor16BelowJButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        self.updateFor16Below();
    }
}
impl std::ops::Deref for ResizeImageJPanel {
    type Target = JPanel;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ResizeImageJPanel {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ResizeImageJPanelAnonymous1 {
    pub base: ActionListener,
    pub jouter: *mut ResizeImageJPanel,
    pub jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>,
}


impl ResizeImageJPanelAnonymous1 {

    pub fn new_struct(jouter: *mut ResizeImageJPanel, jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ResizeImageJPanel, jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).adjustFor16BelowJButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ResizeImageJPanelAnonymous1 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ResizeImageJPanelAnonymous1 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ResizeImageJPanelAnonymous2 {
    pub base: ActionListener,
    pub jouter: *mut ResizeImageJPanel,
    pub jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>,
}


impl ResizeImageJPanelAnonymous2 {

    pub fn new_struct(jouter: *mut ResizeImageJPanel, jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ResizeImageJPanel, jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).adjustFor16AboveJButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ResizeImageJPanelAnonymous2 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ResizeImageJPanelAnonymous2 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ResizeImageJPanelAnonymous3 {
    pub base: ActionListener,
    pub jouter: *mut ResizeImageJPanel,
    pub jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>,
}


impl ResizeImageJPanelAnonymous3 {

    pub fn new_struct(jouter: *mut ResizeImageJPanel, jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ResizeImageJPanel, jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).updateJButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ResizeImageJPanelAnonymous3 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ResizeImageJPanelAnonymous3 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ResizeImageJPanelAnonymous4 {
    pub base: ActionListener,
    pub jouter: *mut ResizeImageJPanel,
    pub jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>,
}


impl ResizeImageJPanelAnonymous4 {

    pub fn new_struct(jouter: *mut ResizeImageJPanel, jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ResizeImageJPanel, jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).aboveJButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ResizeImageJPanelAnonymous4 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ResizeImageJPanelAnonymous4 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ResizeImageJPanelAnonymous5 {
    pub base: Thread,
    pub jouter: *mut ResizeImageJPanel,
    pub jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>,
}

impl crate::Runnable for ResizeImageJPanelAnonymous5 {
    fn run(&mut self) { Self::run(self) }
}

impl ResizeImageJPanelAnonymous5 {

    pub fn new_struct(jouter: *mut ResizeImageJPanel, jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>) -> Self {
        let mut this = Self {
            base: Thread::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ResizeImageJPanel, jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        crate::java::lang::Thread::Thread::subclass(Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone())))))
    }
        

        pub fn run(&mut self) {
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>> = (unsafe { &mut *self.jouter }).getImageProcessorInput();
                let mut size: i32 = (jcall!(imageProcessorInput).getBufferedImageArray().len() as i32).clone();
                let mut bufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>> = jcall!(imageProcessorInput).getBufferedImageArray();
                let mut bufferedImage: Option<Rc<RefCell<BufferedImage>>> = None;
                for index in (0..size) {
                    bufferedImage = { let java_value = (bufferedImageArray[(0) as usize]).clone(); java_value }.clone();
                    { let java_receiver = (unsafe { &mut *self.jouter }).jTextField1.clone(); let java_arguments = ((((jcall!(bufferedImage).getWidth() / 16) + 1) * 16).to_string(),); jcall!(java_receiver).setText(java_arguments.0); };
                    { let java_receiver = (unsafe { &mut *self.jouter }).jTextField2.clone(); let java_arguments = ((((jcall!(bufferedImage).getHeight() / 16) + 1) * 16).to_string(),); jcall!(java_receiver).setText(java_arguments.0); };
                }
                jcall!((unsafe { &mut *self.jouter }).getParent()).repaint();
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                jcall!(logUtil).put(({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).RUN.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
                }
            }
        }
}
impl std::ops::Deref for ResizeImageJPanelAnonymous5 {
    type Target = Thread;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ResizeImageJPanelAnonymous5 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ResizeImageJPanelAnonymous6 {
    pub base: Thread,
    pub jouter: *mut ResizeImageJPanel,
    pub jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>,
}

impl crate::Runnable for ResizeImageJPanelAnonymous6 {
    fn run(&mut self) { Self::run(self) }
}

impl ResizeImageJPanelAnonymous6 {

    pub fn new_struct(jouter: *mut ResizeImageJPanel, jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>) -> Self {
        let mut this = Self {
            base: Thread::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ResizeImageJPanel, jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        crate::java::lang::Thread::Thread::subclass(Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone())))))
    }
        

        pub fn run(&mut self) {
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>> = (unsafe { &mut *self.jouter }).getImageProcessorInput();
                let mut size: i32 = (jcall!(imageProcessorInput).getBufferedImageArray().len() as i32).clone();
                let mut bufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>> = jcall!(imageProcessorInput).getBufferedImageArray();
                let mut bufferedImage: Option<Rc<RefCell<BufferedImage>>> = None;
                for index in (0..size) {
                    bufferedImage = { let java_value = (bufferedImageArray[(0) as usize]).clone(); java_value }.clone();
                    { let java_receiver = (unsafe { &mut *self.jouter }).jTextField1.clone(); let java_arguments = ((jcall!(bufferedImage).getWidth() / 16 * 16).to_string(),); jcall!(java_receiver).setText(java_arguments.0); };
                    { let java_receiver = (unsafe { &mut *self.jouter }).jTextField2.clone(); let java_arguments = ((jcall!(bufferedImage).getHeight() / 16 * 16).to_string(),); jcall!(java_receiver).setText(java_arguments.0); };
                }
                jcall!((unsafe { &mut *self.jouter }).getParent()).repaint();
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                jcall!(logUtil).put(({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).RUN.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
                }
            }
        }
}
impl std::ops::Deref for ResizeImageJPanelAnonymous6 {
    type Target = Thread;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ResizeImageJPanelAnonymous6 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ResizeImageJPanelAnonymous7 {
    pub base: Thread,
    pub jouter: *mut ResizeImageJPanel,
    pub jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>,
}

impl crate::Runnable for ResizeImageJPanelAnonymous7 {
    fn run(&mut self) { Self::run(self) }
}

impl ResizeImageJPanelAnonymous7 {

    pub fn new_struct(jouter: *mut ResizeImageJPanel, jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>) -> Self {
        let mut this = Self {
            base: Thread::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ResizeImageJPanel, jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        crate::java::lang::Thread::Thread::subclass(Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone())))))
    }
        

        pub fn run(&mut self) {
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>> = (unsafe { &mut *self.jouter }).getImageProcessorInput();
                let mut size: i32 = (jcall!(imageProcessorInput).getBufferedImageArray().len() as i32).clone();
                let mut bufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>> = jcall!(imageProcessorInput).getBufferedImageArray();
                let mut bufferedImage: Option<Rc<RefCell<BufferedImage>>> = None;
                for index in (0..size) {
                    bufferedImage = { let java_value = (bufferedImageArray[(0) as usize]).clone(); java_value }.clone();
                    { let java_receiver = (unsafe { &mut *self.jouter }).jTextField1.clone(); let java_arguments = ((jcall!(bufferedImage).getWidth()).to_string(),); jcall!(java_receiver).setText(java_arguments.0); };
                    { let java_receiver = (unsafe { &mut *self.jouter }).jTextField2.clone(); let java_arguments = ((jcall!(bufferedImage).getHeight()).to_string(),); jcall!(java_receiver).setText(java_arguments.0); };
                }
                jcall!((unsafe { &mut *self.jouter }).getParent()).repaint();
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                jcall!(logUtil).put(({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).RUN.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
                }
            }
        }
}
impl std::ops::Deref for ResizeImageJPanelAnonymous7 {
    type Target = Thread;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ResizeImageJPanelAnonymous7 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ResizeImageJPanelAnonymous8 {
    pub base: Thread,
    pub jouter: *mut ResizeImageJPanel,
    pub jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>,
}

impl crate::Runnable for ResizeImageJPanelAnonymous8 {
    fn run(&mut self) { Self::run(self) }
}

impl ResizeImageJPanelAnonymous8 {

    pub fn new_struct(jouter: *mut ResizeImageJPanel, jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>) -> Self {
        let mut this = Self {
            base: Thread::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ResizeImageJPanel, jouter_rc: Option<Rc<RefCell<ResizeImageJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        crate::java::lang::Thread::Thread::subclass(Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone())))))
    }
        

        pub fn run(&mut self) {
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut imageUtil: Option<Rc<RefCell<ImageUtil>>> = ImageUtil::getInstance();
                let mut percent: Option<i32> = Some(((jcall!((unsafe { &mut *self.jouter }).jComboBox1).getSelectedItem()).clone() /* as String */).trim().parse::<i32>().expect("NumberFormatException"));
                let mut percentAsFloat: Option<f32> = Some(jcall!((unsafe { &mut *self.jouter }).floatPercentJTextField).getText().parse::<f32>().unwrap());
                let mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>> = (unsafe { &mut *self.jouter }).getImageProcessorInput();
                let mut files: Vec<Option<Rc<RefCell<File>>>> = jcall!(imageProcessorInput).getFiles();
                let mut generatedBufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>> = Vec::new();
                if ((percentAsFloat).unwrap() as i32) != -1 {
                    generatedBufferedImageArray = { let java_value = (jcall!(imageUtil).createBufferedImage2(jcall!(imageProcessorInput).getBufferedImageArray(), percentAsFloat.clone(), true)).clone(); java_value };
                } else if ((percent).unwrap() as i32) != -1 {
                    generatedBufferedImageArray = { let java_value = (jcall!(imageUtil).createBufferedImageForResize(jcall!(imageProcessorInput).getBufferedImageArray(), percent.clone(), true)).clone(); java_value };
                } else {
                    let mut width: Option<i32> = Some(((jcall!((unsafe { &mut *self.jouter }).jTextField1).getText()).clone() /* as String */).trim().parse::<i32>().expect("NumberFormatException"));
                    let mut height: Option<i32> = Some(((jcall!((unsafe { &mut *self.jouter }).jTextField2).getText()).clone() /* as String */).trim().parse::<i32>().expect("NumberFormatException"));
                    generatedBufferedImageArray = { let java_value = (jcall!(imageUtil).createBufferedImage3(jcall!(imageProcessorInput).getBufferedImageArray(), width.clone(), height.clone(), true)).clone(); java_value };
                }
                let mut araster: Option<Rc<RefCell<Raster>>> = jcall!(generatedBufferedImageArray[(0) as usize]).getAlphaRaster();
                if araster.is_none() {
                    println!("{}", String::from("No Alpha Channel In Result"));
                } else {
                    println!("{}", String::from("Found Alpha Channel In Result"));
                }
                let mut imagePersistanceUtil: Option<Rc<RefCell<ImagePersistanceUtil>>> = ImagePersistanceUtil::getInstance();
                for index in (0..(generatedBufferedImageArray.len() as i32)) {
                    jcall!(imagePersistanceUtil).saveWithBatik(FileWrapperUtil::wrapFile(files[(index) as usize].clone()), generatedBufferedImageArray[(index) as usize].clone());
                }
                jcall!((unsafe { &mut *self.jouter }).getParent()).repaint();
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                jcall!(logUtil).put(({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).RUN.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
                }
            }
        }
}
impl std::ops::Deref for ResizeImageJPanelAnonymous8 {
    type Target = Thread;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ResizeImageJPanelAnonymous8 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



