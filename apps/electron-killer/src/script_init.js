(()=>{
    if(window._debug){
        console.log("[SY]code init!! v2")
    }

    window.autoShowAnswer = localStorage.getItem("autoShowAnswer") === "1";
    window.currentQid = localStorage.getItem("currentQid") || undefined;
    window.answers = {};

    window._show_pointer = false;
    
    window._on_movemove = (e) => { 
        if(window._show_pointer){
            const {pageY,pageX} = e
            cursor_pointer.style.top = pageY+"px";
            cursor_pointer.style.left = pageX+"px";
        }
    };  

    window._on_moveenter = (e) => { 
        if(autoShowAnswer){
            window._show_pointer = true;
            const {pageY,pageX} = e
            cursor_pointer.style.top = pageY+"px";
            cursor_pointer.style.left = pageX+"px";
            cursor_pointer.style.display = 'block';
        }
       
    };  

    window._on_moveout = () => { 
        window._show_pointer = false;
        cursor_pointer.style.display = 'none';
        cursor_pointer.style.left = "-100px"
        cursor_pointer.style.top = "-100px"
    };  


    let style_01 = document.getElementById("style_01")
    if(!style_01){
        style_01 = document.createElement('style')
        document.body.appendChild(style_01)
    }
    style_01.innerHTML = '.__sel_node{cursor:none !important}.__sel_node input{cursor:none !important}'
    //console.log(style_01.outerHTML)

    let debug_pannel = document.getElementById("debug_pannel")

    if(!debug_pannel && window._debug){ 
        debug_pannel = document.createElement("pre");
        debug_pannel.id = "debug_pannel";
        debug_pannel.style.position = "fixed"
        debug_pannel.style.zIndex = "100000"
        debug_pannel.style.left = "24px"
        debug_pannel.style.top = "48px"
        debug_pannel.style.display = window._debug ? "block":"none"
        debug_pannel.style.backgroundColor = "red"
        debug_pannel.style.color = "white"
        debug_pannel.style.borderRadius = "12px"
        debug_pannel.style.padding = "12px"
        
        debug_pannel.style.opacity = "0.8"
        debug_pannel.style.overflow = "auto"
        debug_pannel.style.width = "360px"
        debug_pannel.style.height = "360px"
        document.body.append(debug_pannel)
    }

    let cursor_pointer = document.getElementById("cur_pointer")
    if(!cursor_pointer){ 
        cursor_pointer = document.createElement("div");
        cursor_pointer.id = "cur_pointer";
        cursor_pointer.style.position = "fixed"
        cursor_pointer.style.zIndex = "100000"
        cursor_pointer.style.left = "-100px"
        cursor_pointer.style.top = "-100px"
        cursor_pointer.style.display = "none"
        cursor_pointer.style.width = "18px"
        cursor_pointer.style.height = "24px"
        cursor_pointer.style.marginTop = "-2px"
        cursor_pointer.style.cursor = "none"
        cursor_pointer.style.marginLeft = "5px"
        let innerHTML = '<img style="cursor:none;width:100%;height:100%;" src="data:image/png;base64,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YWRvYmUueG1wAAAAAAA8P3hwYWNrZXQgYmVnaW49Iu+7vyIgaWQ9Ilc1TTBNcENlaGlIenJlU3pOVGN6a2M5ZCI/PiA8eDp4bXBtZXRhIHhtbG5zOng9ImFkb2JlOm5zOm1ldGEvIiB4OnhtcHRrPSJBZG9iZSBYTVAgQ29yZSA5LjEtYzAwMyA3OS45NjkwYTg3ZmMsIDIwMjUvMDMvMDYtMjA6NTA6MTYgICAgICAgICI+IDxyZGY6UkRGIHhtbG5zOnJkZj0iaHR0cDovL3d3dy53My5vcmcvMTk5OS8wMi8yMi1yZGYtc3ludGF4LW5zIyI+IDxyZGY6RGVzY3JpcHRpb24gcmRmOmFib3V0PSIiIHhtbG5zOnhtcD0iaHR0cDovL25zLmFkb2JlLmNvbS94YXAvMS4wLyIgeG1sbnM6ZGM9Imh0dHA6Ly9wdXJsLm9yZy9kYy9lbGVtZW50cy8xLjEvIiB4bWxuczpwaG90b3Nob3A9Imh0dHA6Ly9ucy5hZG9iZS5jb20vcGhvdG9zaG9wLzEuMC8iIHhtbG5zOnhtcE1NPSJodHRwOi8vbnMuYWRvYmUuY29tL3hhcC8xLjAvbW0vIiB4bWxuczpzdEV2dD0iaHR0cDovL25zLmFkb2JlLmNvbS94YXAvMS4wL3NUeXBlL1Jlc291cmNlRXZlbnQjIiB4bXA6Q3JlYXRvclRvb2w9IkFkb2JlIFBob3Rvc2hvcCAyNi4xMCAoTWFjaW50b3NoKSIgeG1wOkNyZWF0ZURhdGU9IjIwMjUtMTAtMjNUMTk6MjU6NDkrMDg6MDAiIHhtcDpNb2RpZnlEYXRlPSIyMDI1LTEwLTIzVDIwOjMwOjU2KzA4OjAwIiB4bXA6TWV0YWRhdGFEYXRlPSIyMDI1LTEwLTIzVDIwOjMwOjU2KzA4OjAwIiBkYzpmb3JtYXQ9ImltYWdlL3BuZyIgcGhvdG9zaG9wOkNvbG9yTW9kZT0iMyIgeG1wTU06SW5zdGFuY2VJRD0ieG1wLmlpZDpkYjhiZjRiZi1jN2YwLTRmNWQtOGUxYy01NDJiNmFkNjBjZmUiIHhtcE1NOkRvY3VtZW50SUQ9ImFkb2JlOmRvY2lkOnBob3Rvc2hvcDowYTMyZDBhMS1mMTc2LTg4NGEtODQ2Yy03ODlmOGNmYTQ5ZmEiIHhtcE1NOk9yaWdpbmFsRG9jdW1lbnRJRD0ieG1wLmRpZDo2YWE4ZGM2MC0yYTVhLTRjOWEtYWY4Mi01OWNiZjlhNDUzNmYiPiA8eG1wTU06SGlzdG9yeT4gPHJkZjpTZXE+IDxyZGY6bGkgc3RFdnQ6YWN0aW9uPSJjcmVhdGVkIiBzdEV2dDppbnN0YW5jZUlEPSJ4bXAuaWlkOjZhYThkYzYwLTJhNWEtNGM5YS1hZjgyLTU5Y2JmOWE0NTM2ZiIgc3RFdnQ6d2hlbj0iMjAyNS0xMC0yM1QxOToyNTo0OSswODowMCIgc3RFdnQ6c29mdHdhcmVBZ2VudD0iQWRvYmUgUGhvdG9zaG9wIDI2LjEwIChNYWNpbnRvc2gpIi8+IDxyZGY6bGkgc3RFdnQ6YWN0aW9uPSJzYXZlZCIgc3RFdnQ6aW5zdGFuY2VJRD0ieG1wLmlpZDpkYjhiZjRiZi1jN2YwLTRmNWQtOGUxYy01NDJiNmFkNjBjZmUiIHN0RXZ0OndoZW49IjIwMjUtMTAtMjNUMjA6MzA6NTYrMDg6MDAiIHN0RXZ0OnNvZnR3YXJlQWdlbnQ9IkFkb2JlIFBob3Rvc2hvcCAyNi4xMCAoTWFjaW50b3NoKSIgc3RFdnQ6Y2hhbmdlZD0iLyIvPiA8L3JkZjpTZXE+IDwveG1wTU06SGlzdG9yeT4gPC9yZGY6RGVzY3JpcHRpb24+IDwvcmRmOlJERj4gPC94OnhtcG1ldGE+IDw/eHBhY2tldCBlbmQ9InIiPz5CR0hAAAAB50lEQVQ4jb2UT6gSURTGv3RkZhRdzKCbEgx57hRF3AkihP8WLmrTIjDoLQVFhRSiRYsWbYSghZC70e3jIZHhKqMEERN3E7lo5yrImHER4407NZFmzzfvwftW53yc+7vn3nu4wH7drtVqJJlMDgCI6XT6Q7lcJgByMKNEIvGWEEKGw6ECYDCbzX7QPBaLvf7fGss+k2VZ3WcY5hoAG8MwW/65QReR5apADIAbRt1qtRK9Xu+rXC73GcDN3cKzZAPgNxJBEKKSJCEYDILjuIooimo0Gj3u9XrpQ6At8TxPAXrMsuyDdrtty2QyTDgcfmQK9Lc4juMdDoceO51O/mou2+fzoV6vw+Px6HmhUIAoinrcaDTg9/u3uwRwC8CRYaRSqXfEhOLx+BtLJBI5mU6ng1ar9cnlcr34zfpu+mzVanVlkBVFIW63+30oFPpotiMAeDqZTP6Yy+WSSJJENE0zDYLdbn8py7KZJv69IwpSVfU4n88PNE3DpZ9fluX7xWLx20UgiqKou96dbrdLzGixWNCfs7Zvgyej0ejcoEqlQkfl18Tuymq1Ph+PxwchnU6HdnPv0NEfN5vNvQA6GqVSiULuGsX0Tz5LR4IgPMxms8lAIHB9s9ls5vP5l36/f7per58B+GpU/gQlUe4Oet9/KAAAAABJRU5ErkJggg=="/>'
        cursor_pointer.innerHTML = innerHTML
        document.body.append(cursor_pointer)
    }
        
    function getIndexFromChar(c){
        return c.charAt(0).toUpperCase().charCodeAt(0) - 'A'.charCodeAt(0);
    }
    function log_debug(...args){
        if(window._debug){
            console.log("[DEG]",...args)
        }
    }
    
    
    window.hasSelectClass = ()=>{
        const items = document.querySelectorAll(".__sel_node")
        return items.length > 0;
    }
    window.isMc = ()=>{
        const items = document.querySelectorAll(".mc-answer-container")
        return items.length > 0;
    }
    
    window.hasQuestionInputItem = (id)=>{
        if(!id){
            return false;
        }
        const item = document.querySelector(".question-stem-"+id)
        return item ? item : false;
    }
    window.handlePointer = ()=>{
        const items = document.querySelectorAll(".mc-answer-container")
        if(items.length === 0){
            log_debug("mc options is null")
            return;
        }

        if(!autoShowAnswer){
            log_debug("autoShowAnswer is false")
            return;
        }
        if(!currentQid){
            log_debug("currentQid is null")
            return;
        }
        if(!answers[currentQid]){
            log_debug("no answers")
            return;
        }
        
        if(answers[currentQid].length !== 1){
            log_debug("no answers")
            return;
        }
        const a = answers[currentQid]
        const index = getIndexFromChar(a)
        if (items[index].className.indexOf("__sel_node") === -1) {
            items[index].className = items[index].className + " __sel_node";
            log_debug("add __sel_node",index)
        }
        const __select = document.querySelector(".__sel_node");
        if(__select){
            const on_movemove = (e) => {
                window._on_movemove(e)
            };
            const on_moveout = (e)=>{        
                window._on_moveout()
            }
            
            const on_mouseenter = (e)=>{
                window._on_moveenter(e)
            }
            __select.addEventListener("mousemove", on_movemove); 
            __select.addEventListener("mouseleave", on_moveout);
            __select.addEventListener("mouseenter", on_mouseenter);
            log_debug("bind evetn!",index)
        }
    }
    window.removePointer = ()=>{
        const __select = document.querySelector(".__sel_node");
        if(__select){
            log_debug("[removePointer]",__select.className)
            __select.className = __select.className.replace(" __sel_node","")
            log_debug("[removePointer]",__select.className)
        }else{
            log_debug("[removePointer] no select node")
        }
    }

    window.createAnswerDiv = ()=>{
        if(!document.querySelector("#answer")){
            const answerSpan = document.createElement("div");
            answerSpan.id = "answer";
            answerSpan.style.position = "fixed"
            answerSpan.style.zIndex = "100000"
            answerSpan.style.right = "18px"
            answerSpan.style.color = "#bdbcbc"
            answerSpan.style.fontSize = "12px"
            answerSpan.style.bottom = "64px"
            document.body.append(answerSpan)
        }
    }
    window.handleJsonParse = (text,o)=>{
        if(o && o.id && o.spid && o.program && o.subject){
            window.answers = {}
            console.log("[SY]01"+text)
        }
    }
    if(!window.orgJsonParse){
        window.orgJsonParse = JSON.parse;
        JSON.parse = function(text) {
            const o = window.orgJsonParse.apply(this, arguments);
            handleJsonParse(text,o)
            return o;
        };
    }

    window.onChangeCid = (questionId)=>{
        window.currentQid = questionId
        localStorage.setItem("currentQid",questionId)
        console.log("[SY]10"+questionId)
    }
    window.handleJsonStringify = (o)=>{
        if(o && o.questionId && o.counter !== undefined){
            if(window.currentQid !== o.questionId){
                window.onChangeCid(o.questionId)
            }
        }else if(o && o.questionId && o.questionNumber !== undefined && o.sectionName !== undefined){
            if(window.currentQid !== o.questionId){
                window.onChangeCid(o.questionId)
            }
        }else if(o && o.targetQuestionId && !o.targetQuestionNumber.startsWith("answer")&& !o.targetQuestionNumber.startsWith("section")){
            if(window.currentQid !== o.targetQuestionId){
                window.onChangeCid(o.targetQuestionId)
            }
        }
    }
    if(!window.orgJsonStringify){
        window.orgJsonStringify = JSON.stringify;
        JSON.stringify = function(o) {
            const r = window.orgJsonStringify.apply(this, arguments);
            window.handleJsonStringify(o)
            return r;
        };
    }

    window.hasQestionNumber = ()=>{
        const sn = document.querySelector(".question-number-display>div")
        return !!sn;
    }

    window.handleKey = ()=>{
        window.autoShowAnswer = !window.autoShowAnswer
        localStorage.setItem("autoShowAnswer",window.autoShowAnswer ? "1":"0");
        if(window.currentQid && (!window.answers[window.currentQid] || window.autoShowAnswer)){
            console.log("[SY]11"+window.currentQid)
        }
    }
    if(!window.keydownBinded){
        window.keydownBinded = true;
        document.addEventListener('keydown', (event) => {
            if (event.ctrlKey) {
                window.handleKey()
            }
        });
    }

    if(!window.loopGetAnswer){
        window.loopGetAnswer = true;
        setInterval(()=>{
            if(!window.hasQestionNumber()){
                window.currentQid = undefined;
            }else{
                console.log("[SY]02")
            }
        },500)
    }
    window.loopGap = 800 
    window.loopGetAnswer1 = false;

    window.loopFunction = ()=>{
        const isMcOption = window.isMc();

        const questionInput = window.hasQuestionInputItem(currentQid)

        const hasQestionNumber = window.hasQestionNumber()
        const hasSelectClassName = window.hasSelectClass();
        const currentAs = answers[currentQid] !==undefined ?  answers[currentQid] : ""
        const currentMcIndex = Boolean(currentAs.length === 1 && isMcOption) ? getIndexFromChar(currentAs) : -1
       
        if(debug_pannel){
             debug_pannel.innerHTML = JSON.stringify({
                hasSelectClassName,
                currentMcIndex,
                currentAs,
                currentQid,
                autoShowAnswer,
                isMcOption,
                questionInput:!!questionInput,
                answers
            },null,2)
            if(!hasQestionNumber){
                debug_pannel.style.display = "none";
            }else{
                debug_pannel.style.display = window._debug ?"none":"block";
            }
        }
            
        if(!autoShowAnswer){
            window.removeAnswer();
            return;
        }
        if(!isMcOption && questionInput){
            if(currentAs.length > 0){
                let item = document.querySelector("#__input_item_res")
                if(!item){
                    item = document.createElement("span")
                    item.id="__input_item_res"
                    item.style.display = 'inline'
                    item.style.paddingLeft = '8px'
                    const {lastElementChild} = questionInput
                    if(lastElementChild){
                        lastElementChild.appendChild(item)
                    }else{
                        questionInput.appendChild(item)
                    }
                }
                item.innerHTML = currentAs
            }
            
        }
         if(isMcOption && currentMcIndex > -1){
            if(!hasSelectClassName){
                window.handlePointer();
            }
        }
    }
    window.removeAnswer = ()=>{
        const hasSelectClassName = window.hasSelectClass();
        if(hasSelectClassName){
            window._on_moveout();
            window.removePointer()
        }
        let item = document.querySelector("#__input_item_res")
        if(item){
            item.remove();
        }
    }

    if(!window.loopGetAnswer1){
        window.loopGetAnswer1 = true;
        setInterval(()=>{
            window.loopFunction()
        },window.loopGap)
    }
    
    window.setAnswers = (answers)=>{
        window.answers = answers;
    }
})()


